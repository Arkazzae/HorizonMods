# He Knocks Twice

![The Postman smiles through the window of a candlelit cabin at midnight](../../docs/heknockstwice.webp)

At night, listen for two knocks. Sometimes the Postman just stands at the window, smiling. Walk past him and only his head follows you. He can also stop to watch in the open, climb a pillar and crawl across the ceiling. The Sack swallows you where you stand. Both take you into the same realm.

The clock starts when you enter the first room. Follow the scratches through three rooms, pass the upside-down tree and step into the fireplace on the far side of the valley. You have **seven minutes** for the whole trip. The timer belongs to the player and survives a reload. Time advances in game ticks while the world runs. At zero, a player in Survival dies. A player in Creative or Spectator returns home.

## Install

Build and install the mod on both the host and the clients using the [Horizon instructions](../../README.md#install). It runs independently of Scarry Christmas. Skyreach is optional. The eclipse uses the opaque scene depth after terrain rendering, including distant terrain. Only the open valley gets this sky. The mod leaves the LOD slider and shader pack selection to the player.

## Horror effects

Each player can choose **Full**, **Reduced** (weaker effects and no camera shake) or **Off**. Two brief distortions follow the knocks. When the Postman catches you, you see through a slit in the fabric. The Sack closes your view to a pinhole. A shadow pulses around the edges during the last minute of the escape.

## Build and test

Use Rust 1.99.1 and the Horizon mod CLI for the revisions in [horizon-mod.toml](mod/horizon-mod.toml). From the repository root run

```sh
tools/heknockstwice test
tools/heknockstwice pack
```

The packaged file is `dist/heknockstwice.hmod`. The two layouts are self-contained. Their palettes, marks and horizontal runs are in `mod/src/realm/`. Each run is a length followed by a palette index, in X, Z, Y order. The first state is air.

### In-game checks

Use a disposable world with operator permissions. Natural encounters start at night in the Overworld. The following commands let you skip the wait.

| Command | Expected result |
| --- | --- |
| `/hkt postman` | Near glass with an open space outside, the Postman knocks twice or watches in silence (40% chance). Otherwise he appears on nearby ground. |
| `/hkt watch` | Force the silent stare. Walk sideways past the glass for up to 6.75 seconds. Watch the head turn in steps while the shoulders stay still. On open ground the stare lasts up to 4.7 seconds. |
| `/hkt sack` | The Sack approaches on foot and swallows a Survival player. |
| `/hkt stop` | End your current chase. |
| `/hkt inside` | Enter the first room and start the clock. |
| `/hkt valley` | Visit the valley under the eclipse. |
| `/hkt out` | Return to your saved position. |

In Creative, try a nine-block pillar, then a wall under a ceiling seven blocks above the ground. The Postman should climb, traverse the underside and drop near the player. Replace stained glass with solid stone to check that the censor bar disappears. Switch to Survival for abduction and the timer.

For the sky comparison use seed 24, six chunks of render distance and 16 chunks of distant terrain. Enter the valley, then use `horizon-ctl camera pose 8192.5 978.9 8224 157 -25 --fov 76`. Check the eclipse behind the roofline with and without Skyreach. Use `horizon-ctl camera off` before leaving.
