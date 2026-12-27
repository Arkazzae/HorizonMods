# Minecraft Mods for Horizon Launcher

**Work in progress.** I make these [Horizon](https://github.com/horizon-rust/horizon) mods for fun in my spare time. I wanted to share them while I work on getting them ready for production. I’m preparing the first release, **0.1.0**. For now you can build each mod from source. Feedback from your own worlds is welcome.

| Mod | Install on | Build from source |
| --- | --- | --- |
| [Skyreach](mods/skyreach) | Client | [`tools/skyreach pack`](mods/skyreach#build-on-linux) |
| [Weatherfront](mods/weatherfront) | Host and players | [`tools/weatherfront pack`](mods/weatherfront#build-and-test) |
| [Wardrobe](mods/wardrobe) | Host and players | [`tools/wardrobe pack`](mods/wardrobe#build-and-test) |
| [Voxtrail](mods/voxtrail) | Host and players | [`tools/voxtrail pack`](mods/voxtrail#build-and-test) |
| [Sightline](mods/sightline) | Client | [`tools/sightline pack`](mods/sightline#build-and-test) |
| [Snowbound](mods/snowbound) | Host and players | [`tools/snowbound pack`](mods/snowbound#build-and-test) |
| [Angler](mods/angler) | Host and players | [`tools/angler pack`](mods/angler#budowanie-moda) |
| [Christmas Friends & Foes](mods/christmasfriends) | Host and players | [`tools/christmasfriends pack`](mods/christmasfriends#build-and-test) |
| [Trailbound](mods/trailbound) | Host and players | [`tools/trailbound pack`](mods/trailbound#build-and-test) |
| [Lifeline](mods/lifeline) | Host and players | [`tools/lifeline pack`](mods/lifeline#build-and-test) |
| [Minecraft Christmas Furniture & Decor](mods/christmasdecor) | Host and players | [`tools/christmasdecor pack`](mods/christmasdecor#build-and-test) |
| [Minecraft Christmas Food & Festivities](mods/christmasfestivities) | Host and players | [`tools/christmasfestivities pack`](mods/christmasfestivities#build-and-test) |
| [Better Perspective](mods/betterperspective) | Client | [`tools/betterperspective pack`](mods/betterperspective#build-and-test) |
| [Toys & Gadgets](mods/toysandgadgets) | Host and players | [`tools/toysandgadgets pack`](mods/toysandgadgets#build-and-test) |
| [He Knocks Twice](mods/heknockstwice) | Host and players | [`tools/heknockstwice pack`](mods/heknockstwice#build-and-test) |
| [Pulse](mods/pulse) | Host and players | [`tools/pulse pack`](mods/pulse#build-and-test) |

## Install

1. Use Minecraft 26.4.1 on Horizon `nightly-2026-12-25-0342a42`.
2. Copy the built `.hmod` files from `dist/` into your instance's `horizon-native-mods` folder.
3. Enable the mods in the launcher, build the native mods and start the game.

## Settings

Join a world once to create `config/<mod id>/client.toml`. Open **Options → Mods →
Config** for Skyreach, Weatherfront, Sightline, Lifeline, Pulse or He Knocks Twice. Press **H** for the Voxtrail
mixer. Changes in these menus update the corresponding TOML file. To edit it
by hand, close the game first. Choice numbers start at zero and colors use
quoted hex values such as `"#f4efe2"`.

Trailbound saves your chalk preferences in Horizon. Open **Options → Mods →
Trailbound → Config** to change opacity, stroke style and width, preview size,
grid and hints.

Skyreach shader controls stay in **Video Settings → Shaders**. The host sets
the [voice port](mods/voxtrail#voice-port) separately in `config/voxtrail/voice-server.toml`.

## [Skyreach](mods/skyreach)

Shaders for water, lava, ice and the sky. Distant terrain adjusts to the weather.
Select **Skyreach** in **Options → Video Settings → Shaders → Shader Packs**.

![Skyreach at sunset on a forest shore](docs/skyreach.png)

## [Weatherfront](mods/weatherfront)

Dig through fresh snow, watch mist roll in at dawn and shelter from
blizzards. Wet clothes make you cool faster. Warm up by a campfire before
you start losing hearts. The host can switch off physical snow and cold
damage separately in [Weatherfront settings](mods/weatherfront#settings).
Works with or without Skyreach.

![Warming up by a campfire during snowfall in a village, with two wetness drops beside the hotbar](docs/weatherfront.png)

*Captured in Horizon with [Skyreach](mods/skyreach).*

## [Wardrobe](mods/wardrobe)

Combine 91 pieces of clothing in seven slots over your armor.
The fishing outfit includes a tackle belt that hides its float while you hold a rod.
[Weatherfront](mods/weatherfront) lets the clothes slow cooling and soaking.
[Trailbound](mods/trailbound) keeps its separate backpack slot.

![A player wearing Santa’s outfit on fresh snow](docs/wardrobe.png)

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

## [Snowbound](mods/snowbound)

Raise huskies and reindeer, hitch a team and steer a sled over snow and ice.
Bring a chest along or take a passenger.

![A reindeer facing four huskies harnessed to a sled on a snowy shore](docs/snowbound.webp)

*Captured in Horizon with [Skyreach](mods/skyreach).*

## [Christmas Friends & Foes](mods/christmasfriends)

Meet 20 creatures across all three vanilla dimensions. Feed penguins raw
cod, trade fruit for stolen goods and watch for venomous centipedes overhead.
[Angler](mods/angler) adds four more fish you can feed to penguins and seals.

![Two penguins facing each other beside a seal on the sea ice](docs/christmasfriends.webp)

*Captured in Horizon with [Skyreach](mods/skyreach).*

## [Angler](mods/angler)

Upgrade your rod at the fishing workbench and fill your album with 33 fish
species from the Overworld, the Nether and the End. The third page covers
four vanilla fish and five new species you can encounter underwater.

![Fishing from a lantern-lit dock beside the Angler workbench at sunrise](docs/angler.webp)

*Captured at sunrise in Horizon with [Skyreach](mods/skyreach).*

## [Trailbound](mods/trailbound)

Mark cave walls, floors, ceilings and wooden signposts with chalk. Right-click
to cycle symbols or sneak and right-click to [draw with friends](mods/trailbound#drawing-together).
Switch between chalk colors from your inventory as you draw. Bind a
[Return Crystal](mods/trailbound#return-crystal) to a signpost to find your way back.
Use a [Meeting Crystal](mods/trailbound#meeting-crystal) to join a friend who has
accepted your request.
Open a backpack in your hand, wear it or set it down to share supplies.
Roll out a sleeping bag and signal friends with a flare.

![A lantern and a caver's backpack beneath a chalk map at a mountain camp](docs/trailbound-skyreach.png)

*Captured in Horizon with [Skyreach](mods/skyreach).*

## [Lifeline](mods/lifeline)

Follow the pulsing heart on the locator bar and hold **Use** for five seconds
to revive a teammate. If they die, their gear stays with the body. After ten
minutes you'll find a skeleton in the same pose. After thirty minutes, bring
a shovel. Hosts can [change the timers and decide who can recover gear](mods/lifeline#host-settings).

![A teammate waiting for help and a heart on the locator bar](docs/lifeline.png)

## [Minecraft Christmas Furniture & Decor](mods/christmasdecor)

Build a holiday cabin with 79 Creative blocks. Sit by the fireplace,
fill stockings and open presents. Run `tools/christmasdecor models` for the
standalone model collection and interactive offline gallery.

![A Christmas tree and presents between a glowing fireplace and a table set for six](docs/christmasdecor.png)

*Captured at dusk in Horizon with [Skyreach](mods/skyreach).*

## [Minecraft Christmas Food & Festivities](mods/christmasfestivities)

Make pierogi at the kitchen table, bake gingerbread and simmer borscht.
Grow pineapples, sunflowers and date palms for your next batch.
Serve fish with vegetables or cook fish soup using cod, salmon or select
catches from [Angler](mods/angler).

![A pot of borscht simmering beside the bread oven, kitchen table and griddle](docs/christmasfestivities.webp)

*Captured in Horizon with [Skyreach](mods/skyreach) and [Furniture & Decor](mods/christmasdecor).*

## [Better Perspective](mods/betterperspective)

Orbit your character with the mouse while you walk, eat or drink.
Hold **Left Alt** and scroll to zoom in for a closer look.

![Third-person view of a player drinking hot cocoa by the fireplace](docs/betterperspective.webp)

*Captured in Horizon with [Skyreach](mods/skyreach), [Food & Festivities](mods/christmasfestivities) and [Furniture & Decor](mods/christmasdecor).*

## [Toys & Gadgets](mods/toysandgadgets)

Swing from a rope or chain, glide down from a cliff, skate on ice or bounce in slime boots.
A handheld sonar, snow launcher and musket round out the eight craftable items.
[Better Perspective](mods/betterperspective) adds animated hands.

![First-person musket with and without animated hands, shown side by side](docs/toysandgadgets.webp)

## [He Knocks Twice](mods/heknockstwice)

Sometimes you hear two knocks. Sometimes you look up and he’s already smiling.
If the Postman or the Sack takes you, you have seven minutes to find your way home.

![The Postman tilts his head and smiles through a cabin window at midnight](docs/heknockstwice.webp)

*Captured in Horizon at midnight with [Skyreach](mods/skyreach).*

## [Pulse](mods/pulse)

![Pulse 0.1.0 CPU timings, pregeneration and profiler commands, HUD and shader support](docs/pulse.png)

Pulse shows frame times and server tick times side by side. Record 200 ticks with `/pulse profile start`, then use `/pulse profile report` to find expensive work. Run `/pulse pregen start 256` to prepare terrain around you.

In the [MerryChristmasCraft test with and without Pulse](mods/pulse#with-and-without-pulse), the final Skyreach and Scarry Christmas runs averaged 27.90 FPS without Pulse and 29.93 FPS with Pulse. The Apple M5 rendered at 2560×1440 with full LOD at 48 chunks. See the [earlier GPU comparison](mods/pulse#in-game-gpu-test) for two Pulse builds and the [CPU measurements](mods/pulse#cpu-microbenchmarks) for individual operations.

Pulse 0.1.0 [coordinates terrain uploads with Skyreach and Scarry Christmas](mods/pulse#shaders-and-distant-terrain), reports LOD activity and can time shader passes on the GPU. It also checks occlusion after camera motion, limits rebuilding after local light changes and prioritizes uploads during vertical travel. Pulse preserves graphics settings and view distances. The [optional Hi-Z and mesh controls](mods/pulse#experimental-controls-on-stock-horizon) run on the stock Horizon build `0342a42` with native mods enabled. See [installation and optional engine patches](mods/pulse#build-and-test).

## License

This repository is licensed under the [MIT License](LICENSE). The [Horizon-derived portions of Pulse](mods/pulse/mod/assets/pulse/licenses/notice.txt) retain their upstream license.

[Contributing](CONTRIBUTING.md)
