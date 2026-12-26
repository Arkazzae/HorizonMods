# Lifeline

Revive a teammate before they die, or come back for your gear. Install on the host and all players for Minecraft 26.4.1 on Horizon `nightly-2026-12-25-0342a42`. Lifeline runs independently and keeps its own saves. Avoid running two mods that intercept the same player death or collect the same drops.

## Rescue

A lethal hit leaves you down for 60 seconds. Crawl to cover or hold **K** for two seconds to give up. You can rebind that key in Controls. Leaving and rejoining preserves the remaining time. Void, world border and forced kills skip the rescue window.

Look for a pulsing heart on the locator bar. Arrows at its edges point towards players outside the bar's field of view. If the bar is showing XP or mount charge, the heart moves to a separate strip. It tracks downed players your client can see in the same dimension, including through walls.

Aim at the player and hold **Use** for five seconds. This pauses their countdown. Releasing, taking damage or losing reach or sight interrupts the rescue. Only one player can help at a time. A successful rescue restores three hearts and gives three seconds of protection. Falling again within five minutes halves the countdown.

![A downed teammate with a heart on the locator bar](../../docs/lifeline.png)

## Recovery

On death, check chat for the coordinates and dimension. A body can store up to 54 stacks, including their item components. Extra stacks drop normally. Lifeline respects `keep_inventory` and leaves XP and other mods' private inventories alone. A void death uses the last recorded footing when available.

- Use the body to browse its contents. Sneak and use to collect everything that fits. Anything left stays there until someone takes it.
- Seven poses reflect the cause and surroundings. A fall scatters the limbs, cold curls the body up and drowning leaves the arms drifting. A nearby wall can support a seated pose.
- After ten minutes, the vanilla skeleton takes the same pose. After another twenty minutes, a mound covers the bones. Use a shovel in your main hand on the mound, then use the exposed skeleton to collect the gear. Digging leaves the terrain intact. The exposed skeleton stays until emptied.

| Exposed skeleton | Buried remains |
| --- | --- |
| ![Vanilla skeleton after a fall](../../docs/lifeline-skeleton.png) | ![Mound with the skull and a bone exposed](../../docs/lifeline-buried.png) |

## Settings

Open **Options → Mods → Lifeline → Config** to toggle the locator hearts, outlines and pulsing, pick both colors or enable an overhead heart or bar. The overhead marker starts off. These settings are saved per client in `config/lifeline/client.toml`.

The host can edit `config/lifeline/server.toml` after opening a world once. Restart the world or server to apply changes. Time is measured in game ticks at 20 ticks per second.

| Setting | Default | Effect |
| --- | --- | --- |
| `downed` | `true` | Enable the rescue window |
| `bodies` | `true` | Store new death drops in bodies |
| `owner_only` | `false` | Restrict digging and recovery to the owner |
| `poses` | `true` | Choose a pose by cause of death. Turn off to always lie on the back |
| `downed_seconds` | 60 | Rescue window, 1–3600 |
| `repeat_window_seconds` | 300 | Time with a shorter second countdown, 0–86400 |
| `revive_seconds` | 5 | Time to hold Use, 0.5–120 |
| `revive_health` | 6 | Health points after rescue, 1–1024, capped at maximum health |
| `protection_seconds` | 3 | Protection after rescue, 0–300 |
| `reach_blocks` | 3.5 | Rescue distance, 1–6, within the player's interaction range |
| `body_seconds` | 600 | Time before skeletonization. Zero disables decay |
| `skeleton_seconds` | 1200 | Additional time before burial. Zero keeps the skeleton exposed |

## Build and test

With Rust 1.99.1 and the pinned Horizon SDK tools installed, run from the repository root.

```sh
tools/lifeline pack
tools/lifeline test
```

Copy `dist/lifeline.hmod` into the instance's `horizon-native-mods` folder, enable the mod and build native mods in the launcher.
