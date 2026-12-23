# IamResponding Live Audio plugin for Trunk Recorder Pro

This plugin sends the audio of radio calls from [Trunk Recorder Pro](https://github.com/TrunkRecorder/trunk-recorder-pro)
to IamResponding (IaR) Live Audio channels. Members of your agency hear the calls in the IaR app while the calls are on the air.

The plugin does not need the simplestream plugin or IaR-Stream.

**Contents**

1. [What you need](#what-you-need)
2. [How the plugin works](#how-the-plugin-works)
3. [Step 1: Get an API key from IamResponding](#step-1-get-an-api-key-from-iamresponding)
4. [Step 2: Install the plugin](#step-2-install-the-plugin)
5. [Step 3: Turn the plugin on](#step-3-turn-the-plugin-on)
6. [Step 4: Enter the API key and get your channels](#step-4-enter-the-api-key-and-get-your-channels)
7. [Step 5: Set up each channel](#step-5-set-up-each-channel)
8. [Step 6: Start recording and check the result](#step-6-start-recording-and-check-the-result)
9. [What IaR shows for each call](#what-iar-shows-for-each-call)
10. [Settings reference](#settings-reference)
11. [Health](#health)
12. [Troubleshooting](#troubleshooting)
13. [Update, turn off, or remove the plugin](#update-turn-off-or-remove-the-plugin)
14. [Settings in config.json](#settings-in-configjson)

> The screenshots in this guide come from Trunk Recorder Pro 0.5.3. A newer version can look a little different.
> The names of the buttons and fields are the same.

## What you need

- Trunk Recorder Pro 0.6.0 or later, the desktop app or the server (`trunk-pro serve`). The [browser version](https://github.com/TrunkRecorder/trunk-recorder-pro/blob/main/docs/install/browser.md) does not support plugins.
- At least one system that Trunk Recorder Pro can record.
- An IamResponding account with administrator rights. You use it to make the API key.
- At least one Live Audio channel in IamResponding.
- An internet connection from the recorder computer. The plugin must reach these two addresses on port 443 (HTTPS):
  - `api-gateway.iamresponding.com` (the list of your channels)
  - `wslb.iamresponding.com` (the audio)

## How the plugin works

```
Radio call  →  Trunk Recorder Pro  →  this plugin  →  IaR Live Audio channel  →  IaR app
```

1. Trunk Recorder Pro decodes a radio call.
2. The plugin checks the call against the rules of each channel that is turned on.
3. If a rule matches, the plugin sends the audio to that channel while the call is on the air.
4. IaR shows the call to the members who listen to that channel.

One IaR channel can carry one talkgroup or many talkgroups. One call can go to more than one channel.

The plugin only works while Trunk Recorder Pro is recording.

## Step 1: Get an API key from IamResponding

The API key tells IaR which account and which channels the plugin can use.

1. Sign in to your IamResponding account with an administrator login.
2. Open the **Admin Functions** menu.
3. Generate an API key.
4. Copy the key.

**Note:** The key gives the plugin access to the Live Audio channels of your account. Step 4 shows how the plugin gets the list of these channels.

**Caution:** Keep the key secret. A person who has the key can send audio to your channels.
If the key becomes known to other people, generate a new key in IaR and replace the key in the plugin.

## Step 2: Install the plugin

Use the plugin store in Trunk Recorder Pro. The store checks the download before it installs it.

1. In the left menu, click **Plugins**.
2. Click the **Install & settings** tab.
3. Find **Find plugins**. It lists the plugins in the store.
4. Find **IamResponding Live Audio**, and click **Install**.
5. Wait. The button shows *Downloading…*, *Checking it…*, and *Installing…*.

When the installation is done, the plugin has a card on the **Install & settings** tab.
A new plugin is **Off**. Trunk Recorder Pro opens the card of the plugin in **Setup**.

![The card of the plugin on the Install & settings tab of the Plugins page](docs/img/plugins-page-card.png)

You can also use the command line:

```
trunk-pro plugin install iarliveaudio
```

If the page shows **Registry unreachable**, click **Check again**. The store needs an internet connection.

**If the plugin is not in the store yet**

- Click **Install from GitHub…**. Enter `https://github.com/IamResponding/trunk-plugin-iarliveaudio`.
  Trunk Recorder Pro marks a plugin that is not in the store as **Not reviewed**. Install only plugins that you trust.
- Or download the release file for your computer from the [releases page](https://github.com/IamResponding/trunk-plugin-iarliveaudio/releases).
  Unpack the file. Click **Add from a file…** on the **Install & settings** tab, and enter the path to the unpacked program.

## Step 3: Turn the plugin on

1. In the left menu, click **Setup**.
2. Click the **Plugins** tab.
3. Find the card **IamResponding Live Audio**. Click the card to open it.
4. Set the switch on the right to **On**.

![The IamResponding Live Audio card in Setup, on the Plugins tab](docs/img/setup-plugins.png)

The card has these controls:

| Control | What it does |
| --- | --- |
| **Open IamResponding Live Audio** | Opens the page of the plugin. You enter the key and set up the channels on that page. |
| **Systems** | One button for each system. A selected button means that the plugin gets the calls of that system. See [Systems on the plugin card](#systems-on-the-plugin-card). |
| **Delay** | Stops live audio. Leave it at **none**. To send audio later, use [Delay (seconds)](#delay-seconds) of the channel. See [Delay](#delay). |

## Step 4: Enter the API key and get your channels

1. Click **Open IamResponding Live Audio**. You can also click **IamResponding Live Audio** in the left menu, under **Plugins**.
2. Scroll down to the **Settings** section at the bottom of the page.
3. Paste the key into the field **IaR Live Audio API key**.
4. Click **Show** to check that the key is correct.
5. Click **Refresh channels**.

![The API key field and the Refresh channels button](docs/img/api-key.png)

The plugin asks IaR which channels your key can use. This takes a few seconds.
Then the page shows one card for each channel in the **Channels** list at the top of the page.
The **Log** at the bottom of the page shows a line such as `this key can send to 21 channel(s)`.

Every new channel is **Off**. The plugin sends nothing to a channel until you set up the channel and turn it on.

![The list of channels. Each channel has a summary line, a switch, and an Edit button](docs/img/channel-list.png)

**If the page shows an error instead**, see [Troubleshooting](#troubleshooting).

**Note:** Do not use the **Add item** button next to **Channels**. The plugin gets the channels from IaR.
To add a channel, add it in IaR. Then click **Refresh channels**.

## Step 5: Set up each channel

Do these steps for each channel that you want to use.

1. Find the card of the channel. Click **Edit**.
2. Check the **Name**. It is the name of the channel in IaR. You cannot change it here.
3. Select the **Scan mode**.
   - If the channel gets one talkgroup, keep **Scan**.
   - If the channel gets more than one talkgroup, read [Scan mode](#scan-mode) first.
4. In **Talkgroup rules**, find **Item 1**.
5. In **Talkgroups**, enter the talkgroups to send. Example: `58909, 58910`.
6. If you have more than one system, click the name of the system in **Systems**. If you select no system, the item applies to all systems.
7. If you need more rules, click **Add item**. Then do steps 5 and 6 again for the new item.
8. Click **Close**.
9. Check the summary line of the card. It lists the scan mode and the talkgroups that the channel sends.
10. Set the switch of the channel to **On**.

![The editor of one channel](docs/img/channel-editor.png)

The plugin saves each change at once. You do not need to restart anything.

**Note:** If you enter an entry that is not a talkgroup, the plugin does not accept the change. It keeps the old settings and reports an error that names the bad entry.
Correct the entry. See [How to write talkgroups](#how-to-write-talkgroups).

## Step 6: Start recording and check the result

1. Start recording in Trunk Recorder Pro. The button at the top of the page must show **Stop**.
2. In the left menu, click **Plugins**. Click the **Health** tab.
3. Find the card **IamResponding Live Audio**.
4. Check that each channel that is on shows **up**.
5. Wait for a call on one of your talkgroups. The row **{channel} packets** goes up and **{channel} last audio** shows **just now**.
6. Open the IaR app and listen to the channel.

See [Health](#health) for an explanation of each line.

## What IaR shows for each call

For each transmission, the plugin sends audio and a *source name*. The IaR app shows the source name as the name of the talker.

The source name is made from the names that you have set up in Trunk Recorder Pro:

- **Talkgroup**: the talkgroup name (alpha tag), or the talkgroup number when the name is not known.
- **Radio**: the alias of the radio, or the radio ID when the alias is not known.

The plugin adds the talkgroup to the source name when the channel can carry more than one talkgroup.
A channel can carry more than one talkgroup when its rules have:

- more than one entry, for example `101, 102`, or
- one entry that matches more than one talkgroup: a range such as `1000-1099`, a pattern such as `507*`, or `0` (every talkgroup).

When the channel can carry only one talkgroup (one plain number such as `101`), the source name is the radio only.

| The channel | Names that Trunk Recorder Pro knows | The source name in IaR |
| --- | --- | --- |
| Carries one talkgroup | Radio alias `Engine 12` | `Engine 12` |
| Carries one talkgroup | Radio ID `1234`, no alias | `1234` |
| Can carry more than one | Talkgroup `FD Disp`, radio alias `Engine 12` | `FD Disp Engine 12` |
| Can carry more than one | Talkgroup `101` with no name, radio ID `1234` | `101 1234` |
| Can carry more than one | A call that is patched to a second talkgroup `FD Tac 2` | `FD Disp, FD Tac 2 Engine 12` |
| Carries one talkgroup | No radio ID in the call | The source name is empty |

When a different radio starts to talk in the same call, the plugin starts a new transmission with the new source name.
IaR then shows each talker as a separate transmission.

### Where the names come from

Set up the names in Trunk Recorder Pro. The plugin does not store names.

- **Talkgroup names**: Click **Setup** > **Systems**. Open the card of the system. Use **Load CSV…** or **Paste from RadioReference…** under **Talkgroups**. The name comes from the **Alpha Tag** column.
- **Radio aliases**: Radios can send their own name over the air (a *talker alias*). Trunk Recorder Pro learns these names automatically. You can also load a list of radio names: click **Unit names** > **Load CSV…** on the card of the system.
- **Which radio name wins**: Use the menu **Which names come first** next to **Unit names**. The choices are **These first, then on-air aliases**, **On-air aliases first**, **Only these**, and **No names**.

A name change applies to the next call. See [Talkgroups and units](https://github.com/TrunkRecorder/trunk-recorder-pro/blob/main/docs/guides/talkgroups-and-units.md) in the Trunk Recorder Pro documentation.

## Settings reference

This section explains each setting. Each setting has the name that you see in the app. The name in `config.json` is in brackets.

### Settings on the plugin card

You find these settings in **Setup** > **Plugins**, on the card **IamResponding Live Audio**.

#### On / Off (`enabled`)

Turns the plugin on or off. Default: **Off**. When the plugin is off, it sends nothing and keeps all its settings.

#### Systems on the plugin card

The card has one button for each system. A selected button means that the plugin gets the calls of that system.
Default: all systems are selected.

If you clear a system, no call of that system reaches the plugin. The rules of your channels for that system then do nothing.

This is different from the **Systems** field in a channel rule. See [Systems (in a rule)](#systems-in-a-rule).

#### Delay

A delay holds the calls back for the number of minutes that you set. Default: **none**.

**Caution:** A delay stops live audio. The plugin sends nothing for a call that is delayed.
Keep the delay at **none**. To send audio later, use the setting [Delay (seconds)](#delay-seconds) of each channel.
Trunk Recorder Pro also has delays in other places. Check that no delay applies to this plugin:
the **Plugin delays** on the card of a system, and **Plugin delays on every system** below the plugin cards.

#### Share decrypted calls (`shareDecrypted`)

This switch only shows when a system has encryption keys. Default: **Off**.

A call that Trunk Recorder Pro decrypts with your keys is not given to any plugin unless you set this switch to **On**.
If the switch is **Off**, the plugin log shows `is not given calls decrypted with your keys`.

**Caution:** Members who listen to the IaR channel hear the decrypted audio.
Set the switch to **On** only when the owner of the system allows it.

### Settings on the page of the plugin

You find these settings under **IamResponding Live Audio** in the left menu.

#### IaR Live Audio API key (`apiKey`)

The key from the admin functions of your IamResponding account. See [Step 1](#step-1-get-an-api-key-from-iamresponding).
Default: empty. The plugin keeps the key as a secret. The field shows dots. Click **Show** to see the key.

If you change the key, the plugin gets the list of channels again.

#### Refresh channels

Asks IaR for the list of channels that your key can use. Click it when:

- you enter the key for the first time,
- you add, remove, or rename a channel in IaR.

Refresh keeps your settings. The plugin matches each channel by its channel ID, not by its name.
If IaR no longer lists a channel (for example, it was deleted in IaR), Refresh removes that channel and its rules from the plugin. The log names each channel that was removed.

#### Channels (`channels`)

One card for each channel that IaR lists. Each card has a summary line, a switch, and an **Edit** button.

The summary line shows the scan mode, the delay (if you set one), and the talkgroups of the channel, in priority order. A `>` between two talkgroups means that the first one has a higher priority.
When the list is long, the line ends with `+N more`. The plugin updates the line when you change the rules.

### Settings of one channel

Click **Edit** on a channel card to see these settings.

#### Name, Channel ID, and Description

These values come from IaR. You cannot change them.
**Description** shows `Not known yet` when IaR does not give a description.

#### On / Off (`enabled`)

Turns the sending of audio to this channel on or off. Default: **Off**.
When the switch is **Off**, the plugin sends nothing to the channel. It keeps the rules.

#### Scan mode

(`scanMode`, with the values `scan` and `priority_scan`. Default: **Scan**)

**Scan mode only matters when more than one talkgroup goes to the same IaR channel.**
If the channel gets only one talkgroup, there is nothing to decide. Keep the default.

A channel can carry only one transmission at a time. The scan mode decides what happens when two talkgroups are on the air at the same time.

**Scan**

- The talkgroup that starts first keeps the channel.
- It keeps the channel until its call ends, or until it is quiet for half a second.
- The audio of the other talkgroup is not sent while the channel is busy. The plugin does not store it for later.
- The order of the talkgroups does not matter.

**Priority scan**

- A talkgroup with a higher priority takes the channel from a talkgroup with a lower priority. The transmission of the lower talkgroup ends. The higher one starts.
- A talkgroup with a lower priority never interrupts a talkgroup with a higher priority.
- Priority comes from the order in which you write the talkgroups. See [Priority](#priority).

Example: A channel carries talkgroup 101 (dispatch) and talkgroup 102 (tactical). Talkgroup 102 starts to talk. Two seconds later, talkgroup 101 starts to talk.

| Scan mode | What the channel carries |
| --- | --- |
| **Scan** | Talkgroup 102 until its call ends. The audio of 101 is not sent in that time. |
| **Priority scan**, with 101 before 102 | Talkgroup 102 first. When 101 starts, 102 stops and 101 takes the channel. |
| **Priority scan**, with 102 before 101 | Talkgroup 102 until its call ends. The audio of 101 is not sent in that time. |

#### Delay (seconds)

(`delaySeconds`. Default: `0`. Maximum: `3600`, which is one hour)

Sends the audio of this channel later. With `300`, IaR gets each transmission five minutes after it was on the air. `0` sends the audio live.

- The delay applies to all talkgroups of the channel. To delay only some talkgroups, use a different IaR channel for them.
- The scan mode works on the calls as they happen, before the delay.
- The plugin keeps the waiting audio in memory. The audio that waits is lost when the plugin or the recorder stops or restarts, when you turn the channel off, and when you change the delay or the API key.
- A change to the talkgroup rules applies to new audio only. Audio that already waits is still sent. To stop it, turn the channel off.
- If the connection to IaR is down when audio is due, that audio is not sent. Audio that is due later stays.

**Caution:** Do not use the **Delay** on the plugin card for this. That delay stops live audio. See [Delay](#delay).

#### Talkgroup rules (`sources`)

A list of *items*. Each item selects some talkgroups, and can limit them to some systems.
Default: no items. A channel with no items sends nothing.
An item with no talkgroups is ignored.

A call goes to the channel when it matches at least one item.

Click **Add item** to add an item. Click **Remove item** to remove it.

#### Systems (in a rule)

(`systems`)

Click the names of the systems that the item applies to. Default: no system selected. If you select no system, the item applies to all systems.

Use this setting when two systems use the same talkgroup number. Talkgroup 101 on system A is not talkgroup 101 on system B.

The plugin uses the *short name* of the system. If you rename a system in Trunk Recorder Pro, the setting follows the new name.

#### Talkgroups (in a rule)

(`talkgroups`)

The talkgroups that the item sends. Default: empty. See the next section.

##### How to write talkgroups

Separate entries with a comma, a space, or a semicolon.

| Entry | What it matches |
| --- | --- |
| `101` | Talkgroup 101 |
| `1000-1099` | Talkgroups 1000 to 1099 |
| `507*` | Talkgroups that start with 507, such as 50712. The `*` stands for any digits. |
| `12?45` | Talkgroups such as 12045, 12145, and 12945. The `?` stands for exactly one digit. |
| `0` | Every talkgroup |

Example: `58909, 58910, 58421`.

If an entry is not one of these forms, the plugin shows an error that names the entry.

##### Priority

In **Priority scan**, the order of the entries sets the priority. There is no separate priority setting.

- **Inside one item**: An entry that is earlier in the list has a higher priority. In `58909, 58910, 58421`, talkgroup 58909 has the highest priority. Talkgroup 58421 has the lowest priority.
- **Across items**: Every entry in an earlier item has a higher priority than every entry in a later item.
- **A talkgroup that you write more than once** has the priority of its first place.
- **Talkgroups that match the same entry** (for example, a range) have the same priority. They do not interrupt each other.

Example: Put the dispatch talkgroups in **Item 1** and `0` (every talkgroup) in **Item 2**.
The channel then carries all calls, and dispatch calls always win.

| Item | Systems | Talkgroups |
| --- | --- | --- |
| Item 1 | (none selected) | `1000-1099, 2001` |
| Item 2 | (none selected) | `0` |

In **Scan** mode, the order does not matter.

## Health

Click **Plugins** > **Health** to see how the plugin works. The card **IamResponding Live Audio** has one row for each channel that is on.

![The totals and the first channel rows on the Health tab](docs/img/health.png)

- **Light and state**: A green light and **up** mean that the plugin is connected to IaR. **down** shows the last error. The state is unknown for a short time while the plugin connects.
- **{channel} packets**: The number of audio packets that this channel has sent since the plugin started. Each packet is 60 milliseconds of audio.
- **{channel} last audio**: How long ago the channel sent audio. It shows `just now`, `12 s ago`, or `5 min ago`.
- **Data**: The bytes of audio that were sent to all channels. This number only goes up. It does not go down when you turn a channel off.

![The packets and last audio lines of each channel](docs/img/health-channels.png)

The numbers **Sent**, **Failed**, **Waiting**, and **Age at delivery** are for plugins that send recorded calls.
This plugin sends live audio, so these numbers stay at 0 or empty. Use the channel rows instead.

If you turn off all channels, the rows disappear. If one channel is **down**, the whole plugin shows a warning. You can then find the problem channel quickly.

## Troubleshooting

The **Log** at the bottom of the plugin page, and the **Log** button on the plugin card, show the messages of the plugin.

| What you see | Cause | Action |
| --- | --- | --- |
| *Enter your IaR Live Audio API key, then Refresh channels* | The key field is empty. | Do [Step 4](#step-4-enter-the-api-key-and-get-your-channels). |
| *IaR Live Audio didn't accept that API key* | The key is wrong, or IaR has removed it. | Copy the key again from IaR, or generate a new key. Do not add spaces before or after the key. |
| *couldn't reach IaR Live Audio* | The recorder computer cannot connect to IaR. | Check the internet connection. Check that your firewall allows the two addresses in [What you need](#what-you-need). |
| *IaR Live Audio answered with HTTP …* | IaR has a problem, or the request was refused. | Try again later. If the problem stays, ask IaR support. |
| *IaR Live Audio sent a channel list this plugin can't read* | IaR sent an unexpected answer. | Try again later. Tell the plugin authors if the problem stays. |
| *No channels are on. Turn one on and add a talkgroup rule.* | All channels are **Off**. | Do [Step 5](#step-5-set-up-each-channel). |
| *IaR Live Audio doesn't list channel … for this key* | A channel that you turned on is not in the list of IaR. | Check that the channel exists in IaR and that the key can use it. Click **Refresh channels**. |
| *"…" isn't a talkgroup* | An entry in **Talkgroups** has a wrong form. | Correct the entry. See [How to write talkgroups](#how-to-write-talkgroups). |
| A channel shows **down** | The connection to IaR failed. The Health tab shows the last error. | Check the internet connection. The plugin tries to connect again by itself. |
| No audio in IaR, but the channels are **up** | A rule, a switch, or a delay stops the audio. | Use the checklist below. |

**Checklist when no audio reaches IaR**

1. Trunk Recorder Pro is recording. The button at the top shows **Stop**.
2. The plugin switch is **On** in **Setup** > **Plugins**.
3. The system is selected on the plugin card.
4. The channel switch is **On**.
5. The talkgroup of the call is in a rule of the channel. Check the summary line of the card.
6. If the rule has a system, it is the system of the call.
7. **Delay** is **none** on the plugin card, and no plugin delay of Trunk Recorder Pro applies to this plugin. See [Delay](#delay).
   If the channel has a [Delay (seconds)](#delay-seconds), wait that long after the call.
8. The call is not decrypted. If it is, see [Share decrypted calls](#share-decrypted-calls-sharedecrypted).
9. In **Priority scan**, a talkgroup with a higher priority is not on the air.

## Update, turn off, or remove the plugin

- **Update**: When the store has a newer version, the plugin card on **Plugins** > **Install & settings** shows **Update to vX**. Click it. Your settings stay. Or run `trunk-pro plugin update iarliveaudio`.
- **Turn off**: In **Setup** > **Plugins**, set the switch to **Off**. The plugin keeps its settings and the key.
- **Remove**: Click **Uninstall** on the plugin card. This deletes the plugin and all its settings, including the API key.

## Settings in config.json

The app writes these settings for you. You only need this section when you edit `config.json` by hand.
The settings are in the entry `iarliveaudio` under `plugins`:

```json
"plugins": {
  "iarliveaudio": {
    "enabled": true,
    "settings": {
      "apiKey": "YOUR-IAR-LIVE-AUDIO-API-KEY",
      "channels": [
        {
          "id": "IAR_CHANNEL_ID",
          "enabled": true,
          "scanMode": "priority_scan",
          "sources": [
            { "systems": ["county_p25"], "talkgroups": ["1000-1099", "2001"] },
            { "systems": [], "talkgroups": ["0"] }
          ]
        }
      ]
    }
  }
}
```

The plugin fills in `name`, `description`, and `sending` for each channel by itself. [examples/settings.json](examples/settings.json) is a full example.

| Key | Default | Value |
| --- | --- | --- |
| `apiKey` | empty | The IaR Live Audio API key. |
| `channels[].id` | none | The channel ID from IaR. |
| `channels[].enabled` | `false` | `true` sends audio to the channel. |
| `channels[].scanMode` | `"scan"` | `"scan"` or `"priority_scan"`. |
| `channels[].delaySeconds` | `0` | Seconds to wait before the audio is sent, 0 to 3600. |
| `channels[].sources[].systems` | `[]` | Short names of systems. An empty list means all systems. |
| `channels[].sources[].talkgroups` | `[]` | Talkgroup entries. See [How to write talkgroups](#how-to-write-talkgroups). |
| `channels[].name`, `description` | filled by the plugin | Read only. Come from IaR. |
| `channels[].sending` | filled by the plugin | Read only. The summary line of the channel card. |

## Multisite

If a system is received at more than one site, the plugin sends one copy at a time for each talkgroup.
It changes to another site only after the current site is quiet. The channel does not get the same audio two times.

## Building

This section is for developers.

You need a recent stable Rust toolchain. The plugin builds Opus from the source in this repository, so you do not need system libraries.
Linux builds need `cmake`. Windows builds need MSVC.

```
cargo build --release
cargo test
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Copyright (C) 2026 RapidSOS / IamResponding.

The GitHub Actions files that build and release the plugin come from the [Trunk Recorder plugin template](https://github.com/TrunkRecorder/trunk-plugin-template) and keep its MIT license. See [NOTICE](NOTICE).
