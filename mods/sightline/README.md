# Sightline

A client-side label for the block or mob under your crosshair.
[Download the preview](https://github.com/Arkazzae/MinecraftMods/releases/tag/sightline-v0.1.0)
and follow the [installation steps](../../README.md#install). Only the player
using the label needs Sightline.

## Customize the label

Open **Options → Mods → Sightline → Config**. Pick a frame, a fading ribbon,
an outlined caption or turn the label off. Change the name color and background
opacity. Captions have no background.

| Position | 0% | 50% | 100% |
| --- | --- | --- | --- |
| Horizontal | Left | Center | Right |
| Vertical | Top | Middle | Bottom |

The label leaves room for the crosshair, boss bars and hotbar. Try 100% horizontal
and 50% vertical to put it on the right. The default is 50% and 0%.

![Sightline settings in Polish](../../docs/sightline-settings.png)

## Choose what you see

Set **Blocks** and **Mobs** separately.

| Mode | What happens |
| --- | --- |
| Show | The name appears after a short glance. |
| Discover | Keep looking at the same type for 1–10 seconds to learn its name. The default is 2 seconds. |
| Mask | The name stays hidden, even if you learned it earlier. |
| Hide | The entire label disappears for this category. |

Choose `???` or a black bar for unknown names. Turn on mob health, block light
level or the registry ID for known names. Light includes daylight and the
space in front of the block. The darkness filter hides labels below light level
3 and resets the discovery timer. Players, armor stands and
invisible mobs are skipped.

Discoveries are local to the player and save folder or server address. The
files live in `horizon-mod-data/sightline/known/`. A session without a stable
world or server identifier keeps discoveries only until you leave.

## Optional exceptions

After opening a world once, edit `config/sightline/rules.txt` and rejoin.
Use one exact registry ID per line. The last matching rule wins. Hiding an
entire category in the menu takes priority over all exceptions.

```text
block minecraft:stone hide
block minecraft:diamond_ore learn
entity minecraft:creeper ???
entity minecraft:cow show
```

## Build and test

Run from the repository root. Packaging downloads the pinned Horizon SDK.

```sh
rustup toolchain install 1.99.1 --profile minimal
cargo +1.99.1 install --locked --git https://github.com/horizon-rust/horizon --rev 0342a42bd8279d6d5ba4b06ef6f3271b797f5667 cargo-horizon-mod
tools/sightline pack
tools/sightline test
```

The archive is written to `dist/sightline.hmod`. To test discovery, enable
IDs and set blocks to Discover. Look at an unfamiliar ore. Its ID should
stay hidden until the name appears. Leave the world and rejoin to check
that the ore is still familiar.
