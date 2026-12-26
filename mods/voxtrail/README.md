# Voxtrail

Proximity voice chat and world acoustics for Horizon. Voices fade with distance.
Walls muffle sound, and rooms reflect it at both the source and the listener.
Adjust voice and world reverb independently in **H → Sound**.

[Download the preview](https://github.com/Arkazzae/MinecraftMods/releases/tag/voxtrail-v0.1.1)
and follow the [installation steps](../../README.md#install) on the host and each player's client.
The integrated server starts the voice service. By default it uses UDP on the
game port and falls back to the game connection when UDP is unavailable.
Server settings live in `config/voxtrail/voice-server.toml`.

## Controls

Change the bindings in **Options → Mods → Voxtrail → Config**. Press **H** in a world to open the mixer.

| Key | Action |
| --- | --- |
| H | Mixer, device selection, mic test and individual player volumes |
| V | Hold to talk |
| R | Hold to whisper |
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

## Build and test

Use Rust 1.99.1 and the Horizon mod CLI at the revision in
[horizon-mod.toml](mod/horizon-mod.toml). Linux builds need pkg-config and
the ALSA development headers. Run from the repository root.

```sh
rustup toolchain install 1.99.1 --profile minimal
cargo +1.99.1 install --locked --git https://github.com/horizon-rust/horizon --rev 0342a42bd8279d6d5ba4b06ef6f3271b797f5667 cargo-horizon-mod
tools/voxtrail test
tools/voxtrail pack
```

The archive is written to `dist/voxtrail.hmod`. For a two-player check, have
the speaker hold V three blocks away. Add a stone wall, remove it, then move
the listener 93 blocks away. Verify the player indicator and audio at each
position. Check both players can mute, then disconnect and confirm capture
closes with the mixer shut.
