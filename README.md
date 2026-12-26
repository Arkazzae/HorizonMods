# MinecraftMods

**Work in progress.** I make these [Horizon](https://github.com/horizon-rust/horizon) mods for fun in my spare time. I wanted to share them while I work on getting them ready for production. I’m preparing the first release, **0.1.0**. For now you can build each mod from source. Feedback from your own worlds is welcome.

| Mod | Install on | Build from source |
| --- | --- | --- |
| [Skyreach](mods/skyreach) | Client | [`tools/skyreach pack`](mods/skyreach#build-on-linux) |
| [Voxtrail](mods/voxtrail) | Host and players | [`tools/voxtrail pack`](mods/voxtrail#build-and-test) |
| [Sightline](mods/sightline) | Client | [`tools/sightline pack`](mods/sightline#build-and-test) |

## Install

1. Use Minecraft 26.4.1 on Horizon `nightly-2026-12-25-0342a42`.
2. Copy the built `.hmod` files from `dist/` in your instance's `horizon-native-mods` folder.
3. Enable the mods in the launcher, build the native mods and start the game.

## [Skyreach](mods/skyreach)

Clouds, weather, water and distant terrain. Snow drifts across frozen rivers,
fog rolls in at dawn and the view distance follows the weather.
Select **Skyreach** in **Options → Video Settings → Shaders → Shader Packs**.

![Skyreach at sunset on a forest shore](docs/skyreach.png)

## [Voxtrail](mods/voxtrail)

Hear nearby players, footsteps and mining through walls and around corners.
Press **H** for the mixer. Hold **V** to talk or **R** to whisper.
Voice uses the [game port over UDP](mods/voxtrail#voice-port), usually 25565 on a dedicated server.

![Voxtrail sound settings with separate voice and world reverb](docs/voxtrail.png)

## [Sightline](mods/sightline)

Point at a block or mob to see its name. Move the label anywhere on screen,
add health or light levels, or start with `???` and learn names as you explore.
Open **Options → Mods → Sightline → Config** to make it yours.

![A bee above a cherry grove with its name, health and ID](docs/sightline.png)

[Contributing](CONTRIBUTING.md)
