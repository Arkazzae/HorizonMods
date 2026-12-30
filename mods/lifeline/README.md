# ![Lifeline](../../docs/banners/lifeline.png)

Follow the heart on the locator bar to rescue a teammate. If you die, return to the coordinates in chat to recover your gear. Even after the bones are buried, your items are still there.

Lifeline runs on its own. Install it on **the host and every player's client** for Minecraft 26.4.1 on Horizon `nightly-2026-12-28-a397cae`. See [Build and test](#build-and-test) for installation steps. Avoid combining it with another mod that handles the same deaths or collects the same drops.

![A downed teammate outlined in red, with a heart on the locator bar above the hotbar](../../docs/lifeline.webp)

## Controls

| Action | Default controls |
| --- | --- |
| Revive a player | Aim at them and hold **Use** (right-click) for 5 seconds. |
| Give up while downed | Hold **U** for 2 seconds. You can rebind this in **Controls**. |
| Browse gear | **Use** the body or exposed skeleton. |
| Collect everything that fits | **Sneak + Use** the body or exposed skeleton. Anything left stays there. |
| Dig up buried gear | **Use** the mound with a shovel in your main hand, then collect the gear from the exposed skeleton. |

## Rescue

A lethal hit gives you **60 seconds** to crawl to safety and wait for help. Leaving and rejoining preserves the remaining time. Void damage, world border damage and forced kills such as `/kill` skip the rescue window.

Look for a red heart at the bottom of the screen. Arrows at the edges tell you which way to turn. The heart pulses faster in the last quarter of the countdown. A green cross replaces it when someone starts helping. If XP or mount charge takes over the locator bar, only the markers move above the status rows. You can see outlines through walls for downed players your client tracks in the same dimension. Your own outline stays hidden in first person.

Get within **3.5 blocks** with a clear line of sight. Only one player can help at a time. The countdown pauses while you help. Releasing **Use**, taking damage, moving out of reach or losing sight resets your progress.

A successful rescue restores **three hearts** and grants three seconds of protection. If you go down again within five minutes, you have 30 seconds to get help.

## Gear recovery

Check chat for the dimension and coordinates. After a void death, Lifeline uses your last recorded footing when available. **Anyone can recover gear by default.** Hosts can [restrict digging and looting to the owner](#host-settings).

| Time since death | What you'll find |
| --- | --- |
| Immediately | A body in one of seven poses. |
| 10 minutes | A vanilla skeleton in the same pose. You can still open it directly. |
| 30 minutes | A mound with bones showing. Dig it up once and the skeleton stays exposed until emptied. |

| After 10 minutes | After 30 minutes |
| --- | --- |
| ![Vanilla skeleton sprawled after a fall](../../docs/lifeline-skeleton.webp) | ![Mound with the skull and a bone exposed](../../docs/lifeline-buried.webp) |

These times follow the world clock, even while the chunk is unloaded. Digging leaves the terrain intact. **Stored items stay until collected.**

The pose depends on the cause of death and the surroundings. A fall leaves the body sprawled, freezing curls it up and drowning leaves the arms drifting. Fire leaves one arm reaching forward. Magic can leave the player kneeling. You may also find them on their back or seated against a wall.

A body holds **54 stacks** with their item components intact. Extra stacks drop normally. Your equipped [Trailbound](../trailbound) pack and its contents, or your [Toys & Gadgets](../toysandgadgets) glider, follow the rest of your equipment. With `keep_inventory` enabled, they stay on your back. Lifeline leaves XP alone.

[Essentials](../essentials) blocks inventory restores until all your bodies are
empty, even in unloaded chunks and after a restart. Lifeline keeps one empty
file per body in `<world>/lifeline/recovery/<owner UUID>/`. The file name is the
body's UUID. Back up this directory with the world. Bodies from older saves
enter the index the first time their chunks load after the update.

## Player settings

Open **Options → Mods → Lifeline → Config**. Changes apply to your own HUD and are saved in `config/lifeline/client.toml`. By default, there's no marker above the player.

| Setting | Default | What it controls |
| --- | --- | --- |
| `compass` | `true` | Hearts on the locator bar |
| `marker` | `2` | Overhead display. `0` shows a heart and bar, `1` shows only the bar, `2` hides both |
| `outline` | `true` | Outlines around downed players |
| `pulse` | `true` | Pulsing hearts while waiting for help |
| `waiting` | `"#f25562"` | Color while waiting |
| `helping` | `"#54ddae"` | Color during a rescue |

## Host settings

Open a world once to create `config/lifeline/server.toml`. Edit the file and restart the world or server. Times use game ticks at 20 ticks per second.

For a solo world with immediate death, private gear and exposed skeletons that never get buried, change these three lines in the generated file.

```toml
downed = false
owner_only = true
skeleton_seconds = 0
```

| Setting | Default | Effect and allowed range |
| --- | --- | --- |
| `downed` | `true` | Enable the rescue window |
| `bodies` | `true` | Store new death drops in bodies |
| `owner_only` | `false` | Restrict digging and recovery to the owner |
| `poses` | `true` | Choose a pose by cause of death. Turn off to always lie on the back |
| `downed_seconds` | `60` | Rescue window, 1–3600 seconds |
| `repeat_window_seconds` | `300` | Going down again within this window halves the timer. 0–86400 seconds, 0 disables the penalty |
| `revive_seconds` | `5` | Time to hold **Use**, 0.5–120 seconds |
| `revive_health` | `6` | Health points after rescue, 1–1024, capped at maximum health. Two points equal one heart |
| `protection_seconds` | `3` | Protection after rescue, 0–300 seconds |
| `reach_blocks` | `3.5` | Rescue distance, 1–6 blocks, capped by the player's interaction range |
| `body_seconds` | `600` | Time from death to skeleton, 0–2592000 seconds. Set to 0 to keep the body indefinitely |
| `skeleton_seconds` | `1200` | **Additional** time from skeleton to burial, 0–2592000 seconds. Set to 0 to prevent burial |

If the file contains invalid TOML, an unknown key or an out-of-range value, Lifeline logs the error and uses the defaults with `owner_only = true`.

## Build and test

With Rust 1.99.1 and the pinned Horizon SDK tools installed, run from the repository root.

```sh
tools/lifeline pack
tools/lifeline test
```

Copy `dist/lifeline.hmod` into the instance's `horizon-native-mods` folder, enable Lifeline and build native mods in the launcher.
