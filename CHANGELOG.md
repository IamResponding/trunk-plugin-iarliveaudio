# Changelog

## [Unreleased]

- The source is public at https://github.com/IamResponding/trunk-plugin-iarliveaudio. The manifest's repository and authors say so.
- Every source file names its copyright holder and license, and a NOTICE file credits the plugin template the CI files come from.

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
