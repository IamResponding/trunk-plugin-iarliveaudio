# Changelog

## [Unreleased]

## [0.3.0]

- Each channel has a **Delay (seconds)** setting, up to 3600 (one hour), like the delay in IaR-Stream. The channel's audio is sent that much later. The default, 0, is live. The delay on the plugin card in Setup is different: it still stops live audio. The plugin card and the plugin page now say so.

## [0.2.2]

- Refreshing the channels removes a channel that IaR no longer lists, such as one deleted in IaR. Before, it stayed in the settings with its rules. The log names each channel that was removed.

## [0.2.1]

- Release builds for macOS are back: one binary for Apple silicon and Intel.

## [0.2.0]

- The source is public at https://github.com/IamResponding/trunk-plugin-iarliveaudio. The manifest's repository and authors say so.
- Every source file names its copyright holder and license, and a NOTICE file credits the plugin template the CI files come from.
- The source name that IaR shows now includes the talkgroup whenever a channel can carry more than one: several entries, or one range, pattern or `0`. Before, a channel with a single range such as `1000-1099` showed the radio only.
- Built on plugin SDK 0.21.0 (was 0.15.1). **This version needs Trunk Recorder Pro 0.6.0 or later.** Version 0.5.3 and older do not run it.
- The release workflow attests build provenance, which the plugin registry checks. `check_manifest.py` is the plugin template's current one.
- The README has step-by-step instructions to install the plugin from the plugin store and set it up, with screenshots. It explains each setting, the scan mode, and the names that IaR shows for talkgroups and radios.

## [0.1.3]

- The plugin is called IamResponding Live Audio.
- Log lines start with the local date and time, like the alerting plugin's: `[2026-11-30 13:48:06]`.

## [0.1.2]

- Health shows one row per channel: its connection, its packet count, and how long ago it last sent audio. Data is a running total of bytes sent.
- Turning every channel off clears the rows instead of leaving old ones showing.

## [0.1.1]

- Each channel's card now shows its scan mode and talkgroups, in priority order, without being opened. A long list ends "+N more".
- The help text explains how Priority scan works: priority runs from the top, inside an item and across items.
- Release builds for macOS (one binary for Apple silicon and Intel) are back.

## [0.1.0]

- First release. Sends Trunk Recorder Pro call audio straight to IamResponding Live Audio channels, with no simplestream or IaR-Stream in between.
- Enter an IaR Live Audio API key and the plugin fetches the channels it can use.
- Per-channel rules pick the systems and talkgroups to send, with Scan and Priority Scan arbitration.
