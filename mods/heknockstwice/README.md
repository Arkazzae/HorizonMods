# ![He Knocks Twice](../../docs/banners/heknockstwice.png)

![The Postman smiles through the window of a candlelit cabin at midnight](../../docs/heknockstwice.webp)

At night, listen for two knocks. Sometimes the Postman just stands at the window, smiling. Walk past him and only his head follows you. He can also stop to watch in the open, climb a pillar and crawl across the ceiling. The Sack swallows you where you stand. Both take you into the same realm.

The clock starts when you enter the first room. Follow the scratches through three rooms, cross the flooded road beneath the floating obelisk and step through the white doorway beyond the tunnel. You have **seven minutes** for the whole trip. The timer belongs to the player and survives a reload. Time advances in game ticks while the world runs. At zero, a player in Survival is thrown back to where the trip began and dies there, so nothing they carried stays behind. A player in Creative or Spectator returns home.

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

## The Sack

A folded Sack props itself up on its claws. Watch the little Santa head hanging from the cord. It turns first, with a quiet click. Hands inside the seam pull the fabric apart before the larger eye opens.

Crouch and give it at least three blocks of space to slip past. It leaves after twelve seconds if undisturbed. Standing nearby, stepping too close or looking away after watching can wake it. Once upright, the Sack walks toward you at about 1.2 blocks per second on flat snow. Its shoulders shift with each step while the eye stays almost still. It keeps the same slow pace when searching. Use cover to break sight.

In open terrain, watch its back after the first few steps. Eight jointed legs unfold, plant their tips and lift the Sack about a block and a half. It keeps walking with its hooves hanging loose. This can happen once per encounter. A low ceiling or missing ground around the Sack prevents the lift. At close range the legs bend and stay spread through the grab and swallow. They retract as the Sack turns toward the tear. Navigation and the damage hitbox stay at ground level.

When the Sack spreads its arms, you have nine ticks to step beyond its reach or break sight. A missed bite leaves it still for fifteen ticks. If it catches you, the seam closes around your view and you enter your own first room. The seven-minute clock starts there.

## Seven minutes to get home

The clock runs across all three rooms and the valley. Entering the valley early gives you more time to cross in silence.

| Time left | What changes |
| --- | --- |
| 7:00 to 5:00 | Figures watch from the road. No timed pursuit starts. |
| 5:00 to 3:00 | Footsteps sound behind you. Doors shift while you look away. The first pursuit can start at 4:40. |
| 3:00 to 1:00 | Nine silhouettes descend toward the water. Hunts can start every 49 seconds. |
| Last minute | The eclipse grows and cracks spread across the obelisk. The Postman can rush you every 25 seconds without his usual hesitation. |

While another encounter is running, the next scheduled hunt is skipped. A clear hit hurts you and the hunter disappears. The clock keeps running. A fatal hit sends you home before it lands. With [Lifeline](../lifeline) installed you arrive on the ground, where friends can help you up. Nothing hunts or carries off a player who is already down.

At the end of the tunnel, the Postman can be waiting beside the road even during the quiet period. His head follows you while he leans forward and smiles. He gives you seven ticks after you pass him, then runs up behind you. The white doorway always takes you home.

On about one visit in fourteen a much larger Postman hangs motionless in the clouds to the left of the eclipse. Look at him, turn far enough to put him behind you, then look back.

Figures on the road cast no shadows and cannot attack or block the route. Each player sees their own witnesses. The valley changes out of sight. At the first footsteps, stop, look back toward the two doors by the red threshold, then face the obelisk. Listen for two knocks and check the doors again. Once you pass beneath the stone, look back from the plaza. In the tunnel, walk toward the light before checking the entrance again.

These changes use client-side models. Each player sees their own version of the road, and the extra walls fade when approached. They provide no cover against the hunter. The original collision shapes and the seven-minute timer remain in effect. Leaving the dimension resets the scene.

## Private valleys

Each player gets a separate Horizon runtime dimension from the first sack room to the white doorway. Only the owner can enter. The server saves and unloads empty instances and keeps their folders for the next visit. If the server has reached its runtime level limit, a new arrival stays outside and can try again. Old saves in the shared realm transfer to the player's own instance with the existing deadline. A player saved in the former village starts at the flooded road.

The sky shows distant roads with a single silhouette, a gate and a suspended stone on each one. The layout varies by player and shifts with the viewpoint. The images use the sky shader alone and reveal no other players or server data.

To check isolation, enter `/hkt valley` on two clients. Both should arrive at the same coordinates in different `heknockstwice:solitude/<uuid>` levels. A block placed on one road must leave the other unchanged. Run `/hkt pursuit` on each client and leave with `/hkt out` on just one. The other player's timer and pursuit should continue.

## Optional voice echo

With Voxtrail on the host and clients, enable **Let the Postman mimic my voice** in Voxtrail’s mod settings. Speak in proximity chat with another player connected. During a mimic or false departure, you may hear your own words slowed and distorted from the apparition's direction. In your private valley the echo comes from the direction of the distant islands. The first cue plays four seconds after you reach the valley, then every 47 seconds if you have spoken again. Only you hear the effect. Voxtrail uses the latest phrase once, up to 1.6 seconds of outgoing speech kept locally for up to a minute. He Knocks Twice sends only the time and position of the sound cue. With voice disabled or absent, the mimic still imitates a chest, eating and building.

## Horror effects

Each player can choose **Full**, **Reduced** (weaker effects and no camera shake) or **Off**. Two brief distortions follow the knocks. When the Postman catches you, you see through a slit in the fabric. The Sack closes a vertical seam across your view. A shadow pulses around the edges during the last minute of the escape.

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
| `/hkt mimic` | Listen behind your shoulder in the Overworld or toward the islands in the valley. With Voxtrail enabled, speak in chat first. |
| `/hkt logout` | Face another visible player 3–18 blocks away. Their departure message and replacement silhouette appear only for you. They stay connected. |
| `/hkt pursuit` | In the realm, start a hunt without waiting for the next attempt. |
| `/hkt smile`, `/hkt shade` | Turn toward the peripheral grin. In an open field, look away from the distant silhouette and back twice. |
| `/hkt peek`, `/hkt reflection`, `/hkt ceiling` | Check the edge of a tree, a pane of glass or a low ceiling. These apparitions are visible only to you. |
| `/hkt passenger` | With a second player in sight, look at the space just over their shoulder. |
| `/hkt sack` | Face six blocks of clear ground. Crouch to watch the folded Sack, then stand and look away. Use Survival to test a dodge or capture. |
| `/hkt stop` | End your current encounter or apparition. |
| `/hkt inside` | Enter the first room and start the clock. |
| `/hkt valley` | Visit the valley under the eclipse. |
| `/hkt later` | In Creative, advance the escape clock to 5:00, 3:00, 1:00 and back to 7:00. |
| `/hkt giant` | In Creative in the valley, face yaw 121°, pitch −29° to see the giant. Turn around and check again. |
| `/hkt out` | Return to your saved position. |

In Creative, use `/hkt postman` away from windows and try a nine-block pillar, then a wall under a ceiling seven blocks above the ground. The Postman should climb, traverse the underside and drop near the player. Replace stained glass with solid stone to check that the censor bar disappears. Switch to Survival for abduction and the timer.

For the sky comparison use seed 24, six chunks of render distance and 16 chunks of distant terrain. Enter the valley, then use `horizon-ctl camera pose 8192.5 977.65 9288.5 180 -14 --fov 76`. Check the eclipse to the left of the obelisk with and without Skyreach. Use `horizon-ctl camera off` before leaving.
