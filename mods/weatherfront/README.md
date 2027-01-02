# ![Weatherfront](../../docs/banners/weatherfront.png)

Weatherfront adds local weather, snow accumulation, cold and heat to
the Overworld. Install the same build on the **host and every player**.
A single install covers singleplayer. Joining a server without Weatherfront
requires turning it off in the launcher. [Skyreach](../skyreach) is optional.

![Weatherfront showing the warmth gauge beside the hotbar during snowfall](../../docs/weatherfront.webp)

## Staying warm

The gauge beside the hotbar shows warmth. Arrows point right as you warm
up and left as you cool down. One to three blue drops show how wet you are.
The gauge turns red when you have a quarter of your warmth left.
Without clothing, wading soaks you in about 15 seconds and diving takes four. Snow alone can
raise wetness to 50%. In a cold biome, a soaked player can lose heat
twice as fast as a dry one.

With [Wardrobe](../wardrobe), equipped clothing reduces heat loss by
up to 65% and blocks up to 60% of rain and snow before drying is applied.
Only boots slow soaking in shallow water. Diving still takes four seconds
to soak you. Clothes never restore lost heat or remove existing wetness.
The tooltip for an outfit adds up its layers and applies both limits.
The fishing outfit blocks 60% of precipitation and cuts heat loss by 36%.
Wear the oilskin hat too and heat loss falls by 40% in total. The deck boots
slow soaking while wading by 20%. The tackle belt is cosmetic.
Weatherfront runs independently when Wardrobe is absent.

Get under a roof to stay out of the wind and stop getting wetter. A roof
alone can still be cold. Move close to a lit campfire or furnace to dry out
and warm up. With [Deepwild](../deepwild#hot-springs) installed, an Embercup
warms you too, and so does the Warmed effect of a hot bath.

At zero warmth you can lose one heart every four seconds. Ordinary cold
stops at three hearts. **A blizzard can kill you outdoors.** Peaceful
difficulty, creative mode and spectators are exempt from these hits.
Vanilla hazards such as powder snow still work as usual. Exposure pauses
outside the Overworld, persists across reconnects and resets on death.

## Keeping cool

In deserts, badlands, savannas, jungles, mangrove swamps and warm oceans the
same gauge has a second side. Once the warmth is full and the sun still
burns, red climbs over it and the icon changes to a sun. The gauge counts as
overheated from three quarters on. You then get hungry faster. At full heat
you lose one heart every four seconds, and ordinary heat stops at three
hearts. **A heat wave can kill you outdoors.**

Shade helps most in dry air. Under a tree in the jungle it is almost as hot as
beside it. Water cools you at once, and wet clothes go on cooling while they
dry. Damp air keeps them wet longer and makes sweat useless. Warm clothes from
[Wardrobe](../wardrobe) make the heat worse.

Milk, a water bottle and a slice of melon cool you. From
[Food & Festivities](../foodandfestivities) so do lemonade, strawberry shake,
snatcher juice, dried fruit compote, mint candy, ice pancakes and soup that has gone cold in a
[flask](../foodandfestivities#the-flask). Milk and water from the flask cool you too.

## Weather of warm lands

The host plans this weather for every player and follows the calendar of the
world, so all players in one place see the same.

- **Wall of sand.** It stands on the horizon about a minute before it arrives.
  Inside it you see less than 40 blocks, the wind pushes you and the sun is
  gone. A roof keeps all of it out. A thunderstorm of the game brings one to
  dry lands too.
- **Heat wave.** On about every fourth day the desert is far hotter from
  morning to evening. The sky turns pale and pools of water that are not there
  lie on the distant sand. With Skyreach the air shimmers too.
- **Dust devils.** Small whirls wander over sand around noon. They pick up
  dropped items and toss whoever walks into them.
- **Freezing nights.** Between dusk and dawn the desert is as cold as a snowy
  biome, a little more gently.
- **Downpour.** Clouds tower over the jungle around noon, then a wall of rain
  comes, pours for about two minutes and stops at once.
- **Steam.** While the sun dries the ground after a downpour, the air is so
  damp that clothes hardly dry.
- **Morning fog.** It lies between the trunks until two hours after sunrise,
  and the crowns stand out of it.
- **Cyclone.** Rare and long. The wind turns around a calm eye where the sky
  opens, then the other side arrives. With [Hydroflow](../hydroflow) and
  Skyreach the sea rises before the rain and stays rough in the eye.

Savannas get a weaker version of the weather of deserts.

All of it shows without a shader pack as well. The mod then draws the walls, the
haze and the fog in one pass of its own, and that pass costs nothing in clear
weather. Under Skyreach they come from the pack, with its light. Other packs
only get the colour and the reach of the fog.

An operator can call each of them for the land they stand in:

```mcfunction
/weatherfront sandstorm
/weatherfront heatwave
/weatherfront downpour
/weatherfront cyclone
/weatherfront clear
```

## Settings

Open **Options → Mods → Weatherfront → Config** or close the game and edit
`config/weatherfront/client.toml` after the first launch.

```toml
weather = true
snow_cover = true
warmth = true
gauge = 0
physical_snow = true
cold_damage = true
heat_damage = true
```

- **Local weather effects** adds morning mist, snow squalls and dust in dry
  biomes. The game decides when it rains or snows. Each client simulates a
  moving 64 × 64 grid, ten cells high, with 64 blocks per cell on each axis.
  Skyreach reads this map for clouds and precipitation. With experimental
  clouds enabled and **Cloud formation** set to **Auto**, a broad vertical spread of cloud water and
  rising air favour taller clouds. Shallow layers favour sheets and rolls.
  A fixed formation in Skyreach has no effect on snow accumulation or
  exposure. On entry or after a teleport outside the grid, the first
  14 shader updates cover the five rows around the player. The full map
  still takes 179 updates.
- **Dynamic snow cover** adds visual detail to stairs, bottom slabs, fences,
  walls, gates and plants. It requires local weather effects. When physical
  snow is off, it also draws snow on the ground.
- **Warmth and wetness HUD** works independently of weather effects.
  Hiding the gauge leaves the host's survival rules in force.
- **Gauge style** selects a single bar (0), a thermometer with arrows
  pointing up or down (1), or two bars (2). In the last style the lower
  blue bar shows wetness.
- **Host: physical snow** places vanilla snow layers on exposed ground.
  You can dig them up. Switching this off starts a gradual thaw.
- **Host: cold damage** enables frost on the screen and freezing damage.
- **Host: heat damage** lets full heat take health. The gauge works without it.

The last three options apply to worlds you host, including LAN. A dedicated
server reads `config/weatherfront/server.toml` at startup of the Overworld.
It creates the file if missing. If `physical_snow` or `cold_damage` is missing
or invalid, all rules stay off until you fix the file and restart. A file from
an older version has no `heat_damage`. Heat damage is then on.

```toml
physical_snow = true
cold_damage = true
heat_damage = true
```

## Where snow settles

The host checks a five-by-five chunk area around each active player.
The same spot gets one turn roughly every 20 seconds. Snow respects
`minecraft:max_snow_accumulation_height` up to three layers. The usual value
of one gives a single layer. Grass blocks and mycelium get at most one layer
and doorways at most two. Glass and ice stay clear.

A roof stops new accumulation underneath it. Bright block light or clear
weather removes one layer per pass. The mod tracks its own piles in the
world save. It leaves existing snow and piles you add to by hand alone.
Snow outside the active area waits until a player returns. Vanilla snowfall,
melting and block updates still apply.

## Build and test

Use the [pinned Horizon mod CLI](../../README.md#build-from-source), Rust 1.99.1
and Python 3 to read the Wardrobe outfit recipes at build time.
From the repository root, run

```sh
tools/weatherfront test
tools/weatherfront pack
cargo +1.99.1 test --locked --manifest-path mods/weatherfront/mod/Cargo.toml
```

Put `dist/weatherfront.hmod` in the [test instance](../../README.md#install)
and compile the native mixin in the launcher.

### Snow and cold regression

Use a disposable world with commands enabled. These commands replace blocks
and change the biome and game rules. Fly to the platform in creative mode.

```mcfunction
tp @s 0 145 0
fill -11 140 -11 11 140 11 minecraft:spruce_planks
fillbiome -12 132 -12 11 163 11 minecraft:snowy_plains
tp @s 0 141 -9 0 25
gamerule minecraft:random_tick_speed 0
gamerule minecraft:max_snow_accumulation_height 3
gamerule minecraft:advance_weather false
fill -8 144 3 -6 144 5 minecraft:glass
setblock 6 141 4 minecraft:lantern
setblock -2 141 5 minecraft:snow[layers=2]
weather thunder
tick sprint 1500
```

1. Check for three layers at `4 141 -6` and bare planks at `-7 141 4` and
   `6 141 5`. Dig up one pile and replace it by hand. Reopen the world,
   run `/weather clear` and then `/tick sprint 1500`. The two manual piles
   should remain. Repeat with Skyreach enabled.
2. On normal difficulty, disable natural health regeneration and switch to
   survival. Run `/weather rain` and `/tick sprint 10500` outside. Expect
   three hearts. Place a lit campfire beside you and watch the gauges recover.
3. On LAN, turn cold damage off on the host and on for a guest. At zero
   warmth the guest should keep their health. Swap the settings. The guest
   should take damage in a blizzard even with their HUD hidden.
