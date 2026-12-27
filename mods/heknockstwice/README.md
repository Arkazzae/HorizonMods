# He Knocks Twice

![The Postman smiles through the window of a candlelit cabin at midnight](../../docs/heknockstwice.webp)

At night, listen for two knocks. Sometimes the Postman just stands at the window, smiling. Walk past him and only his head follows you. He can also stop to watch in the open, climb a pillar and crawl across the ceiling. The Sack swallows you where you stand. Both take you into the same realm.

The clock starts when you enter the first room. Follow the scratches through three rooms, pass the upside-down tree and step into the fireplace on the far side of the valley. You have **seven minutes** for the whole trip. The timer belongs to the player and survives a reload. Time advances in game ticks while the world runs. At zero, a player in Survival dies. A player in Creative or Spectator returns home.

## Install

Build and install the mod on both the host and the clients using the [Horizon instructions](../../README.md#install). It runs independently of Scarry Christmas. Skyreach is optional. The eclipse uses the opaque scene depth after terrain rendering, including distant terrain. Only the open valley gets this sky. The mod leaves the LOD slider and shader pack selection to the player.

## Night encounters

On ordinary nights in the Overworld, awake Survival and Adventure players get a one-in-eight chance of an event every 1,200 ticks between 13,500 and 22,500. Once you reach the last stage, ten percent of subsequent event rolls can lead to a chase. If the scene needs a door, window or another player and none is available, you hear footsteps instead. A natural hunt gives you the following night off. Escaping the realm gives you two nights off.

Each player has a saved history. Only nights with a successful natural encounter count, at most once per night. Sleeping through the night and operator commands do not advance the count.

| Encounter night | What can happen |
| --- | --- |
| 1 | Footsteps, knocks or movement on the roof |
| 2 | Familiar sounds, a smile or a reflection |
| 3 | A figure behind a tree, at a distance or over another player's shoulder. A rare bedside encounter can now happen on waking. |
| 4 | A window visit, stalking, a figure that moves when you blink or movement overhead |
| 5 | An open door can let him in. Another player may seem to disconnect. |
| 6 | He tries to slide a letter with your name under a closed door. Later rolls draw from the full set of encounters. |

The Postman can watch, stalk or come to a window without attacking. After a visit he follows the wall and turns the corner where there is room. His head leads the turn. Watch the snow behind him for three-toed tracks that fade after 18 seconds. A feigned retreat can turn into an ambush.

His expression stays consistent throughout a visit. He may give you a tight smile, raise just one corner, stretch a thin line twice or flash a crescent that suddenly vanishes. Sometimes he keeps a blank face. His jaw stays closed as he runs, climbs and crawls. Only a grab opens it briefly. Use `/hkt watch` repeatedly to compare expressions across visits.

Some encounters start with an uncertain approach. For that encounter the Postman may advance only while you watch, creep closer when you look away, or alternate between walking and freezing on his own schedule. His reaction stays consistent until he breaks away or settles into an ambush.

Look up in rooms with a clear ceiling. The Postman can hang upside down and smile as you pass. His head tracks you while his claws stay planted. He can disappear once you turn away or drop and leave. A hunter already crawling across the ceiling can pause in the same pose before continuing the chase. Breaking the supporting block releases him.

In roughly one hunt out of four, the Postman can fold backwards and run on his hands and feet for up to 1.8 seconds. He needs a clear view and at least five blocks of separation when he starts. His head keeps facing his target. This changes neither his speed nor his reach.

A chase lasts at most 21 seconds. Break sight and sneak away in darkness. He checks the last place he saw you, and sprinting or mining can give him another clue. If he loses the trail, he searches nearby and leaves. Only a clear view lets him grab you.

In the realm, the first pursuit attempt comes after 20 seconds. Further attempts come every 55 seconds, with a shorter interval in the final minute. A clear hit hurts you and the hunter disappears. The seven-minute timer keeps running.

Look above the valley rooftops near the eclipse. Nine human silhouettes hang motionless high above the snow. They stay fixed in the world and cast no shadows. They cannot attack or block a path.

## Optional voice echo

With Voxtrail on the host and clients, enable **Let the Postman mimic my voice** in Voxtrail’s mod settings. Speak in proximity chat with another player connected. During a mimic or false departure, you may hear your own words slowed and distorted from the apparition's direction. Only you hear the effect. Voxtrail uses the latest phrase once, up to 1.6 seconds of outgoing speech kept locally for up to a minute. He Knocks Twice sends only the time and position of the sound cue. With voice disabled or absent, the mimic still imitates a chest, eating and building.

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
| `/hkt visit` | Try a window visit with knocking or a silent stare. Keep the outside of the wall clear and watch him round the corner. |
| `/hkt bridge` | Face a clear 16-block stretch of ground in Creative. Watch him fold backwards mid-run. |
| `/hkt perch` | Face into a room with a flat ceiling 4–11 blocks overhead. Walk sideways, then break the block above his body. |
| `/hkt doubt` | Alternate between staring and looking away. Repeat the command to sample different reactions. This preview ends without a grab. |
| `/hkt observe`, `/hkt stalk` | Look at him in the open, then look away. These encounters end without a grab. |
| `/hkt ambush`, `/hkt feint` | Approach the waiting figure or keep watching the false retreat. Both can turn into a chase. |
| `/hkt steps`, `/hkt knock`, `/hkt roof` | Stop walking to hear two more steps. Use a closed door for knocks and a roof exposed to the sky for overhead sounds. |
| `/hkt letter` | Stand inside a closed door with a flat floor. A strip of paper bearing your name slides in and retracts. |
| `/hkt intruder` | Leave both sides of an open door clear. He walks in and stares. Close the door before he crosses to block him. |
| `/hkt blink` | Look across open ground. The silhouette closes the distance during a blink on Full. |
| `/hkt paralysis` | Test the bedside figure. Full suppresses walking for up to 1.6 seconds. Jump to break free. Reduced and Off leave movement alone. |
| `/hkt mimic` | Listen behind your shoulder. With Voxtrail enabled, speak in chat first. |
| `/hkt logout` | Face another visible player 3–18 blocks away. Their departure message and replacement silhouette appear only for you. They stay connected. |
| `/hkt pursuit` | In the realm, start a hunt without waiting for the next attempt. |
| `/hkt smile`, `/hkt shade` | Turn toward the peripheral grin. In an open field, look away from the distant silhouette and back twice. |
| `/hkt peek`, `/hkt reflection`, `/hkt ceiling` | Check the edge of a tree, a pane of glass or a low ceiling. These apparitions are visible only to you. |
| `/hkt passenger` | With a second player in sight, look at the space just over their shoulder. |
| `/hkt sack` | The Sack approaches on foot and swallows a Survival player. |
| `/hkt stop` | End your current encounter or apparition. |
| `/hkt inside` | Enter the first room and start the clock. |
| `/hkt valley` | Visit the valley under the eclipse. |
| `/hkt out` | Return to your saved position. |

In Creative, use `/hkt postman` away from windows and try a nine-block pillar, then a wall under a ceiling seven blocks above the ground. The Postman should climb, traverse the underside and drop near the player. Replace stained glass with solid stone to check that the censor bar disappears. Switch to Survival for abduction and the timer.

For the sky comparison use seed 24, six chunks of render distance and 16 chunks of distant terrain. Enter the valley, then use `horizon-ctl camera pose 8192.5 978.9 8224 157 -25 --fov 76`. Check the eclipse behind the roofline with and without Skyreach. Use `horizon-ctl camera off` before leaving.
