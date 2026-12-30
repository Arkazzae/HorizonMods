# ![Voxtrail](../../docs/banners/voxtrail.png)

Proximity voice chat and world acoustics for Horizon. Voices fade with distance.
Walls muffle sound, and rooms reflect it at both the source and the listener.
Adjust voice and world reverb independently in **H → Sound**.

[Build the mod](#build-and-test) and follow the [installation steps](../../README.md#install).
Use the client build for each player, including the host of a LAN world.
Use the dedicated server build on a standalone server.
Update the host and all listeners together for voice anywhere in the world.
Positions from −2048 to 2047.9375 blocks on each axis still use the original
packet format. Older receivers ignore frames with wider positions.

![Voxtrail sound settings with separate voice and world reverb](../../docs/voxtrail.webp)

The mixer saves to `config/voxtrail/client.toml`. On the first run it imports
the old `horizon-mod-data/voxtrail/voice.txt`, including mute, microphone and
per-player volume. Edit the TOML file with the game closed. If the file cannot
be read, Voxtrail starts with the microphone and other players muted.
The mixer warns you and leaves the file alone. Changes then last only until
you quit. Fix the file and restart the game to restore saved settings.

## Voice port

If UDP fails, voice uses the game connection. The mixer under **H** shows
a yellow warning. You can keep talking, though speech may arrive later.
The host can find the active port in the game log by searching for
`voxtrail: voice chat listens on UDP port`.

The default `voice_port = 0` follows the game port. A dedicated server uses
`--port`, then `server-port` in `server.properties`, then **25565 UDP**. In LAN
worlds, Voxtrail tries the port a guest used to join and may pick a free UDP
port if that one is busy. TCP and UDP are separate.

To use a fixed port, edit `config/voxtrail/voice-server.toml` on the host
and restart the world or server. For example, to use **25566 UDP**, set

```toml
voice_port = 25566
```

If your public voice address or port differs, set `voice_host` to the external
address, for example `"voice.example.org:25566"`. Guests need no config edits.

## Controls

Change the bindings in **Options → Mods → Voxtrail → Config**. Press **H** in a world to open the mixer.

| Key | Action |
| --- | --- |
| H | Mixer, device selection, mic test and individual player volumes |
| V | Hold to talk |
| ` (left of 1) | Hold to whisper |
| M | Toggle microphone mute |
| N | Toggle deafen and mute |

Whispers carry 8 blocks, normal speech 40 and shouts 72 at the default range.
The host can change the range. Voice stays within the current dimension.

Push to talk is the default. When another voice user joins, Voxtrail opens
the input device for its level meter and speech processing. Mute closes it.
In a solo world only the microphone panel or a local test opens the input.
The **Listen** test plays your voice back locally. Switch to voice activation
in the Microphone panel if you want to speak without holding a key.

World acoustics work in single player. Music, interface sounds and ambient
beds keep their original mix. For a quick comparison, mine a block outdoors
and repeat inside a stone tunnel, then adjust **World Reverb**.

## Optional He Knocks Twice integration

**Let the Postman mimic my voice** is off by default in Voxtrail's mod settings.
With both mods installed and another player connected, enable it and speak in proximity chat.
Use `/hkt mimic` within a minute to test the effect. Only you hear the lowered, delayed echo.
The latest 1.6 seconds of your own outgoing speech are kept in memory for up to a minute.
The echo never reads incoming voice audio, opens the microphone, saves a recording or sends extra voice packets.
The echo works in the Overworld and your own private He Knocks Twice dimension.
In the valley, listen toward the distant islands. Each phrase plays at most once.
Muting, deafening, entering an unrelated dimension or disabling the setting clears the phrase.
Microphone tests do not supply speech.

## Build and test

Use the [pinned Horizon tools](../../README.md#build-from-source). On Linux,
the client build needs pkg-config and the ALSA development headers. Run
the commands from the repository root.

```sh
tools/voxtrail test
tools/voxtrail pack
tools/voxtrail server
```

| Command | Archive | Install on |
| --- | --- | --- |
| `tools/voxtrail pack` | `dist/voxtrail.hmod` | Players' clients and LAN hosts |
| `tools/voxtrail server` | `dist/server/voxtrail.hmod` | Dedicated servers |

Install one archive per instance. Both builds use the same mod ID, version,
voice protocol and achievements. The dedicated server forwards voice packets
without opening audio devices or linking ALSA. This avoids a conflict with
the Linux server build's audio dependencies.

For a two-player check, have
the speaker hold V three blocks away. Add a stone wall, remove it, then move
the listener 93 blocks away. Verify the player indicator and audio at each
position. Check both players can mute, then disconnect and confirm capture
closes with the mixer shut.
