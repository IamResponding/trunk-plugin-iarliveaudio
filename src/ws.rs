// Copyright (C) 2026 RapidSOS / IamResponding
// SPDX-License-Identifier: GPL-3.0-or-later

//! One WebSocket to IaR Live Audio per channel, on its own thread, so a slow or dead connection
//! never stalls the recorder. The thread logs in, sends what the lane queues, pings every
//! [`PING_EVERY`], and reconnects with backoff. Live audio isn't queued while disconnected: it
//! would be out of date by the time it arrived. A channel with a delay has its audio wait here, in
//! memory, until it's due ([`Waiting`]); it waits through a lost connection too, and is dropped
//! only if it comes due while the connection is down.

use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::json;
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::channel::Cmd;

/// Commands queued for the worker. About 15 seconds of 60 ms packets.
const QUEUE: usize = 256;
/// The same for a channel with a delay: about 4 minutes. The worker takes no commands while it's
/// connecting, and audio that isn't due yet mustn't be lost to that.
const DELAYED_QUEUE: usize = 4096;
/// Delayed audio this far past its time is dropped rather than sent.
const LATE: Duration = Duration::from_secs(5);
const PING_EVERY: Duration = Duration::from_secs(30);
const BACKOFF_START: Duration = Duration::from_secs(2);
const BACKOFF_MAX: Duration = Duration::from_secs(30);
/// How long a read or write may block: short, so queued commands go out promptly.
const POLL: Duration = Duration::from_millis(50);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

/// What the worker has seen, for the plugin's health report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkStats {
    pub connected: bool,
    /// Successful connections so far.
    pub connects: u64,
    /// Connections lost after they were up. Live audio sent while down was dropped, so a live lane
    /// must end its transmission when this changes.
    pub losses: u64,
    /// Why the last attempt failed. Empty once connected.
    pub last_error: String,
    /// Commands dropped because the link was down or its queue was full.
    pub dropped: u64,
    /// Audio packets written to the connection, and their bytes, so far.
    pub packets: u64,
    pub bytes: u64,
    /// Unix seconds when the last audio packet was written (0: none yet).
    pub last_audio: f64,
}

/// A channel's connection. Dropping it stops the worker after it sends what's queued. What's still
/// waiting out a delay is dropped, and a transmission that is part sent is ended.
pub struct Link {
    tx: SyncSender<(Instant, Cmd)>,
    stats: Arc<Mutex<LinkStats>>,
    _worker: JoinHandle<()>,
}

impl Link {
    /// Start connecting to `<base><channel_id>` with `api_key`, to send each command
    /// `delay` after it's queued. Returns at once.
    pub fn start(base: &str, channel_id: &str, api_key: &str, delay: Duration) -> Link {
        let (tx, rx) = mpsc::sync_channel(if delay.is_zero() { QUEUE } else { DELAYED_QUEUE });
        let stats = Arc::new(Mutex::new(LinkStats::default()));
        let (url, key, worker_stats) = (format!("{base}{channel_id}"), api_key.to_string(), stats.clone());
        let worker = thread::spawn(move || run(&url, &key, rx, delay, &worker_stats));
        Link { tx, stats, _worker: worker }
    }

    /// Queue a command. Never blocks: a full queue drops it and counts the drop.
    pub fn send(&self, cmd: Cmd) {
        if self.tx.try_send((Instant::now(), cmd)).is_err() {
            update(&self.stats, |s| s.dropped += 1);
        }
    }

    pub fn stats(&self) -> LinkStats {
        self.stats.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

/// Commands the worker has taken that aren't sent yet, oldest first, each with when it was queued.
struct Waiting {
    delay: Duration,
    queue: VecDeque<(Instant, Cmd)>,
    /// The server has had a transmission's `tx_start` over this connection, and not its `tx_end`.
    open: bool,
    /// Part of a delayed transmission was lost, so the rest of it is dropped: the server can't
    /// place audio whose `tx_start` it didn't get. The next `tx_start` ends this.
    skipping: bool,
}

impl Waiting {
    fn new(delay: Duration) -> Waiting {
        Waiting { delay, queue: VecDeque::new(), open: false, skipping: false }
    }

    fn push(&mut self, item: (Instant, Cmd)) {
        self.queue.push_back(item);
    }

    /// How long until the next command is due.
    fn next_in(&self, now: Instant) -> Option<Duration> {
        self.queue.front().map(|(at, _)| (*at + self.delay).saturating_duration_since(now))
    }

    /// The next command to send now, if one is due. Adds what it drops on the way to `dropped`.
    fn take_due(&mut self, now: Instant, dropped: &mut u64) -> Option<Cmd> {
        while self.next_in(now)?.is_zero() {
            let (at, cmd) = self.queue.pop_front()?;
            if !self.delay.is_zero() {
                if self.is_late(at, now) {
                    self.skipping = true;
                } else if cmd.is_start() {
                    self.skipping = false;
                }
                // The end of a transmission the server has open is always sent.
                if self.skipping && !(self.open && cmd.is_end()) {
                    *dropped += 1;
                    continue;
                }
            }
            if cmd.is_start() {
                self.open = true;
            } else if cmd.is_end() {
                self.open = false;
            }
            return Some(cmd);
        }
        None
    }

    /// While disconnected: drops live commands, and delayed ones too late to send. How many.
    fn drop_stale(&mut self, now: Instant) -> u64 {
        let before = self.queue.len();
        while self.queue.front().is_some_and(|(at, _)| self.delay.is_zero() || self.is_late(*at, now)) {
            self.queue.pop_front();
            self.skipping = true;
        }
        (before - self.queue.len()) as u64
    }

    fn is_late(&self, at: Instant, now: Instant) -> bool {
        now.saturating_duration_since(at + self.delay) > LATE
    }

    /// The connection is gone, and with it any transmission it was carrying.
    fn lost(&mut self) {
        self.skipping |= self.open;
        self.open = false;
    }

    /// The channel is stopping: the `tx_end` of the transmission the server has open, if any.
    fn closing(&mut self) -> Option<Cmd> {
        let open = std::mem::take(&mut self.open);
        self.queue.drain(..).map(|(_, cmd)| cmd).find(|cmd| open && cmd.is_end())
    }
}

fn run(url: &str, api_key: &str, rx: mpsc::Receiver<(Instant, Cmd)>, delay: Duration, stats: &Mutex<LinkStats>) {
    let mut waiting = Waiting::new(delay);
    let mut backoff = BACKOFF_START;
    loop {
        match connect(url, api_key) {
            Ok(mut ws) => {
                backoff = BACKOFF_START;
                update(stats, |s| {
                    s.connected = true;
                    s.connects += 1;
                    s.last_error.clear();
                });
                let outcome = pump(&mut ws, &rx, &mut waiting, stats);
                waiting.lost();
                update(stats, |s| s.connected = false);
                match outcome {
                    Ok(()) => return,
                    Err(e) => update(stats, |s| {
                        s.last_error = e;
                        s.losses += 1;
                    }),
                }
            }
            Err(e) => update(stats, |s| s.last_error = e),
        }
        // Wait out the backoff, dropping live audio as it arrives: the lane will end its
        // transmission when it sees the connection change. Delayed audio that isn't due yet stays.
        let deadline = Instant::now() + backoff;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            match rx.recv_timeout(left.min(POLL * 4)) {
                Ok(item) => waiting.push(item),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            let dropped = waiting.drop_stale(Instant::now());
            if dropped > 0 {
                update(stats, |s| s.dropped += dropped);
            }
        }
        backoff = (backoff * 2).min(BACKOFF_MAX);
    }
}

/// Send and receive until the plugin drops the link (`Ok`) or the connection fails (`Err`).
fn pump(ws: &mut Socket, rx: &mpsc::Receiver<(Instant, Cmd)>, waiting: &mut Waiting, stats: &Mutex<LinkStats>) -> Result<(), String> {
    set_timeouts(ws);
    let mut last_ping = Instant::now();
    loop {
        let wait = waiting.next_in(Instant::now()).map_or(POLL, |due| due.min(POLL));
        let stopping = match rx.recv_timeout(wait) {
            Ok(item) => {
                waiting.push(item);
                rx.try_iter().for_each(|item| waiting.push(item));
                false
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => true,
        };
        let mut dropped = 0;
        while let Some(cmd) = waiting.take_due(Instant::now(), &mut dropped) {
            send(ws, cmd, stats)?;
        }
        if dropped > 0 {
            update(stats, |s| s.dropped += dropped);
        }
        if stopping {
            if let Some(end) = waiting.closing() {
                send(ws, end, stats)?;
            }
            let _ = ws.close(None);
            return Ok(());
        }
        match ws.read() {
            Ok(Message::Close(_)) => return Err("IaR Live Audio closed the connection".into()),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(format!("connection lost ({e})")),
        }
        if last_ping.elapsed() >= PING_EVERY {
            ws.send(Message::Ping(Vec::new().into())).map_err(|e| format!("ping failed ({e})"))?;
            last_ping = Instant::now();
        }
    }
}

fn send(ws: &mut Socket, cmd: Cmd, stats: &Mutex<LinkStats>) -> Result<(), String> {
    match cmd {
        Cmd::Control(text) => ws.send(Message::Text(text.into())).map_err(|e| format!("send failed ({e})")),
        Cmd::Audio(packet) => {
            let len = packet.len() as u64;
            ws.send(Message::Binary(packet.into())).map_err(|e| format!("send failed ({e})"))?;
            update(stats, |s| {
                s.packets += 1;
                s.bytes += len;
                s.last_audio = unix_secs();
            });
            Ok(())
        }
    }
}

/// Connect, with the key in the header, then log in as IaR-Stream does. Errors never carry the key.
fn connect(url: &str, api_key: &str) -> Result<Socket, String> {
    let mut request = url.into_client_request().map_err(|_| "bad channel address".to_string())?;
    let key = HeaderValue::from_str(api_key).map_err(|_| "the API key has characters a header can't carry".to_string())?;
    request.headers_mut().insert("X-Api-Key", key);
    let (mut ws, _) = tungstenite::connect(request).map_err(|e| format!("couldn't connect ({e})"))?;
    let login = json!({ "action": "login", "v": 1, "api_key": api_key, "access_token": null }).to_string();
    ws.send(Message::Text(login.into())).map_err(|e| format!("login failed ({e})"))?;
    Ok(ws)
}

fn set_timeouts(ws: &Socket) {
    let tcp = match ws.get_ref() {
        MaybeTlsStream::Plain(s) => Some(s),
        MaybeTlsStream::Rustls(s) => Some(s.get_ref()),
        _ => None,
    };
    if let Some(tcp) = tcp {
        let _ = tcp.set_read_timeout(Some(POLL));
        let _ = tcp.set_write_timeout(Some(WRITE_TIMEOUT));
    }
}

fn update(stats: &Mutex<LinkStats>, f: impl FnOnce(&mut LinkStats)) {
    f(&mut stats.lock().unwrap_or_else(|p| p.into_inner()));
}

fn unix_secs() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELAY: Duration = Duration::from_secs(60);

    fn control(action: &str) -> Cmd {
        Cmd::Control(json!({ "action": action, "sourceName": "\"action\":\"tx_end\"" }).to_string())
    }

    /// One transmission (start, packets `n` and `n + 1`, end), a second between its commands.
    fn transmission(w: &mut Waiting, at: Instant, n: u8) {
        for (i, cmd) in [control("tx_start"), Cmd::Audio(vec![n]), Cmd::Audio(vec![n + 1]), control("tx_end")].into_iter().enumerate() {
            w.push((at + Duration::from_secs(i as u64), cmd));
        }
    }

    fn take_all(w: &mut Waiting, now: Instant) -> (Vec<Cmd>, u64) {
        let mut dropped = 0;
        let sent = std::iter::from_fn(|| w.take_due(now, &mut dropped)).collect();
        (sent, dropped)
    }

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn delayed_commands_keep_their_spacing() {
        let (t0, mut w) = (Instant::now(), Waiting::new(DELAY));
        transmission(&mut w, t0, 1);
        assert!(take_all(&mut w, t0 + secs(59)).0.is_empty(), "not yet");
        assert_eq!(w.next_in(t0 + secs(59)), Some(secs(1)));
        assert_eq!(take_all(&mut w, t0 + secs(60)).0, [control("tx_start")]);
        assert_eq!(take_all(&mut w, t0 + secs(61)).0, [Cmd::Audio(vec![1])]);
        assert_eq!(take_all(&mut w, t0 + secs(63)), (vec![Cmd::Audio(vec![2]), control("tx_end")], 0));
    }

    #[test]
    fn without_a_delay_everything_goes_at_once() {
        let (t0, mut w) = (Instant::now(), Waiting::new(Duration::ZERO));
        w.push((t0, control("tx_start")));
        w.push((t0, Cmd::Audio(vec![1])));
        assert_eq!(take_all(&mut w, t0 + secs(30)).0.len(), 2, "however long connecting took");
        w.push((t0, Cmd::Audio(vec![2])));
        assert_eq!(w.drop_stale(t0), 1, "while disconnected, live audio is dropped");
    }

    #[test]
    fn a_lost_connection_drops_the_rest_of_its_transmission_only() {
        let (t0, mut w) = (Instant::now(), Waiting::new(DELAY));
        transmission(&mut w, t0, 1);
        transmission(&mut w, t0 + secs(20), 5);
        assert_eq!(take_all(&mut w, t0 + secs(61)).0.len(), 2, "its start and first packet");
        w.lost();
        assert_eq!(w.drop_stale(t0 + secs(62)), 0, "nothing is too late yet");
        assert_eq!(take_all(&mut w, t0 + secs(63)), (vec![], 2), "the server has no start for these");
        assert_eq!(take_all(&mut w, t0 + secs(83)).0.len(), 4, "the next one is whole");
    }

    #[test]
    fn what_comes_due_while_disconnected_is_dropped_and_the_rest_waits() {
        let (t0, mut w) = (Instant::now(), Waiting::new(DELAY));
        transmission(&mut w, t0, 1);
        transmission(&mut w, t0 + secs(20), 5);
        // Down until the first one's start and first packet are too late to send.
        assert_eq!(w.drop_stale(t0 + secs(60) + LATE + Duration::from_millis(1500)), 2);
        assert_eq!(take_all(&mut w, t0 + secs(66)), (vec![], 2), "no audio without its start");
        assert_eq!(take_all(&mut w, t0 + secs(83)).0.len(), 4);
    }

    #[test]
    fn stopping_ends_an_open_transmission_and_drops_what_waits() {
        let (t0, mut w) = (Instant::now(), Waiting::new(DELAY));
        transmission(&mut w, t0, 1);
        take_all(&mut w, t0 + secs(61));
        assert_eq!(w.closing(), Some(control("tx_end")));
        assert!(w.queue.is_empty());
        transmission(&mut w, t0, 1);
        assert_eq!(w.closing(), None, "nothing was sent of this one, so there's nothing to end");
    }
}
