# HorizonMods

Nineteen native Minecraft mods for [Horizon Launcher](https://github.com/horizon-rust/horizon).
The first release, **0.1.0**, is in development. Build individual mods from
source for **Minecraft 26.4.1** on Horizon **`nightly-2026-12-28-a397cae`**.

[Screenshots](#screenshots) · [Build from source](#build-from-source) · [Install](#install) · [Settings](#settings) · [Contribute](CONTRIBUTING.md)

## Client only

Install these on the computer of each player who wants the feature.

| Mod | What it adds | Build command |
| --- | --- | --- |
| [Better Perspective](mods/betterperspective) | Free third-person camera, animated hands and bodies for blows, tools and meals | `tools/betterperspective pack` |
| [Frost UI](mods/frostui) | Custom menus, movable HUD widgets, winter snow, inventory blur and an offline layout editor | `tools/frostui pack` |
| [Sightline](mods/sightline) | Names, health and light levels under the crosshair | `tools/sightline pack` |
| [Skyreach](mods/skyreach) | Water, lava, ice and sky shaders with weather-dependent terrain distance | `tools/skyreach pack` |

## Host only

Install this on the dedicated server or the computer hosting the world.
Joining players can use the commands and dialogs without installing Essentials.

| Mod | What it adds | Build command |
| --- | --- | --- |
| [Essentials](mods/essentials) | Homes, teleport requests, sleep and dimension rules, permissions and inventory recovery | `tools/essentials pack` |

## Host and players

Use the same version on the host and every player's client.

| Mod | What it adds | Build command |
| --- | --- | --- |
| [Angler](mods/angler) | Rod upgrades, a fishing minigame and a 33-species album | `tools/angler pack` |
| [Deepwild](mods/deepwild) | Ice caves, harvestable frost gardens, echo ice and the Icicle Lurker | `tools/deepwild pack` |
| [Food & Festivities](mods/foodandfestivities) | Kitchen stations, crops, a food journal, appetite and extra hearts for a varied diet | `tools/foodandfestivities pack` |
| [Friends & Foes](mods/friendsandfoes) | 19 creatures across three dimensions, breeding and animal equipment | `tools/friendsandfoes pack` |
| [Furniture & Decor](mods/furnitureanddecor) | 79 interactive furniture and decoration blocks for Creative | `tools/furnitureanddecor pack` |
| [He Knocks Twice](mods/heknockstwice) | Night encounters with the Postman and a seven-minute escape | `tools/heknockstwice pack` |
| [Lifeline](mods/lifeline) | Teammate rescue and gear recovery after death | `tools/lifeline pack` |
| [Pulse](mods/pulse) | Frame and tick timings, profiling, optimizations and chunk pregeneration | `tools/pulse pack` |
| [Snowbound](mods/snowbound) | Sleds, husky teams and reindeer | `tools/snowbound pack` |
| [Toys & Gadgets](mods/toysandgadgets) | Grappling hooks, a glider, skates, sonar and weapons | `tools/toysandgadgets pack` |
| [Trailbound](mods/trailbound) | Shared chalk drawings, signposts, travel crystals and backpacks | `tools/trailbound pack` |
| [Voxtrail](mods/voxtrail) | Proximity voice chat and room acoustics | `tools/voxtrail pack` |
| [Wardrobe](mods/wardrobe) | 91 pieces of clothing in seven slots over armor | `tools/wardrobe pack` |
| [Weatherfront](mods/weatherfront) | Physical snow, fog, blizzards, wetness and cold | `tools/weatherfront pack` |

## Build from source

Run commands in Bash from the repository root. Start with rustup and install
the Horizon CLI at the revision pinned in the mod manifests.

```sh
rustup toolchain install 1.99.1 --profile minimal
cargo +1.99.1 install --locked --git https://github.com/horizon-rust/horizon --rev a397caeaceaf33013856fcc42e439022effa5edb cargo-horizon-mod
```

| Additional requirement | Where you need it |
| --- | --- |
| Node.js 24+ | Angler, Better Perspective, Deepwild, Food & Festivities, Friends & Foes, Frost UI, Furniture & Decor, Snowbound, Toys & Gadgets and Wardrobe |
| Python 3.9+ | Deepwild, Trailbound, Wardrobe, Furniture & Decor model archives, Angler model exports and selected Pulse tools |
| Python 3.11+ and rsync | Skyreach. Its [shader tests](mods/skyreach#build-on-linux) also require `horizon-shader`. |
| pkg-config and ALSA development headers | Voxtrail on Linux |

Pick one build command from the tables above. For example, to build Angler
and run its tests, use the following commands.

```sh
tools/angler pack
tools/angler test
```

Every mod supports `pack` and `test`. Start with `pack` on a fresh checkout
so the Horizon CLI can fetch the pinned SDK into `.horizon/` before any
standalone Cargo tests. Some mods run tests during packaging as well.
The scripts copy shared sources and generate any required assets.
For Skyreach and Weatherfront, the CLI reports that native mixins require
the launcher. The scripts still check the archives. The launcher compiles
the native code during installation.

## Install

1. Select the matching Minecraft and Horizon versions in your launcher instance.
2. Copy the selected `.hmod` files from `dist/` into the instance's `horizon-native-mods` folder.
3. Enable the mods in the launcher, build native mods and start the game. Rebuild native mods after replacing an archive.

### Upgrading from the Christmas builds

Back up the world before replacing these mods. The new packages use different
registry IDs. Existing blocks, items, entities and their inventories do not
migrate automatically. Keep the original world with its matching builds and
try the new packages in a fresh world first.

| Old namespace | New namespace | New archive |
| --- | --- | --- |
| `christmasdecor:` | `furnitureanddecor:` | `furnitureanddecor.hmod` |
| `christmasfestivities:` | `foodandfestivities:` | `foodandfestivities.hmod` |
| `christmasfriends:` | `friendsandfoes:` | `friendsandfoes.hmod` |

Remove the old archives from the test instance. Install the matching new
versions on the host and all clients. If you use Better Perspective, update
it on each client so it recognizes the new IDs. Update commands and data
packs that reference the old namespaces.

## Settings

For [Essentials](mods/essentials), open `/essentials admin` in the world.
Use `/essentials help` for available commands and `/essentials lang pl` for Polish.

Join a world once, then open **Options → Mods** and select the mod's configuration.
For mods that save settings to `config/<mod id>/client.toml`, close the game before
editing the file by hand. Choice numbers start at zero and colors use quoted hex
values such as `"#f4efe2"`.

- Open [Frost UI’s offline editor](web/index.html) locally to edit a layout. In either menu, **F9** reloads it and **F8** toggles the original screen.
- Press **J** for the [food journal](mods/foodandfestivities#food-journal).
- Select **Skyreach** in **Options → Video Settings → Shaders → Shader Packs**.
- Press **H** for the [Voxtrail mixer](mods/voxtrail#controls). The host sets the [voice port](mods/voxtrail#voice-port) separately.
- [Trailbound](mods/trailbound) stores chalk preferences in Horizon.

## Screenshots

### [Skyreach](mods/skyreach)

![Skyreach at sunset on a forest shore](docs/skyreach.webp)

### [Weatherfront](mods/weatherfront)

![Warming up by a campfire during snowfall in a village, with two wetness drops beside the hotbar](docs/weatherfront.webp)

### [Deepwild](mods/deepwild)

![An Icicle Lurker facing a lantern on the ice bridge, with Echo Blossom on the wall](docs/deepwild-ambush.webp)

[Ambush on the bridge](mods/deepwild#icicle-lurker) · Staged in an Ice Rift with Skyreach and ray tracing.

![Ice ferns beneath an arch of luminous crystals and echo ice in a naturally generated Frost Garden, with Skyreach shaders](docs/deepwild.webp)

### [Wardrobe](mods/wardrobe)

![A player wearing Santa’s outfit on fresh snow](docs/wardrobe.webp)

### [Voxtrail](mods/voxtrail)

![Voxtrail sound settings with separate voice and world reverb](docs/voxtrail.webp)

### [Sightline](mods/sightline)

![A bee above a cherry grove with its name, health and ID](docs/sightline.webp)

### [Snowbound](mods/snowbound)

![A reindeer facing four huskies harnessed to a sled on a snowy shore](docs/snowbound.webp)

### [Friends & Foes](mods/friendsandfoes)

![Two penguins facing each other beside a seal on the sea ice](docs/friendsandfoes.webp)

### [Angler](mods/angler)

![Fishing from a lantern-lit dock beside the Angler workbench at sunrise](docs/angler.webp)

### [Trailbound](mods/trailbound)

![A lantern and a caver's backpack beneath a chalk map at a mountain camp](docs/trailbound-skyreach.webp)

### [Lifeline](mods/lifeline)

![A teammate waiting for help and a heart on the locator bar](docs/lifeline.webp)

### [Furniture & Decor](mods/furnitureanddecor)

![A Christmas tree and presents between a glowing fireplace and a table set for six](docs/furnitureanddecor.webp)

### [Food & Festivities](mods/foodandfestivities)

![A pot of borscht simmering beside the bread oven, kitchen table and griddle](docs/foodandfestivities.webp)

### [Better Perspective](mods/betterperspective)

![Third-person view of a player drinking hot cocoa by the fireplace](docs/betterperspective.webp)

### [Toys & Gadgets](mods/toysandgadgets)

![First-person musket with and without animated hands, shown side by side](docs/toysandgadgets.webp)

### [He Knocks Twice](mods/heknockstwice)

![The Postman tilts his head and smiles through a cabin window at midnight](docs/heknockstwice.webp)

### [Pulse](mods/pulse)

![Pulse 0.1.0 CPU timings, pregeneration and profiler commands, HUD and shader support](docs/pulse.webp)

### [Essentials](mods/essentials)

![Essentials cover art with the /essentials admin command beside a floating island with a house, chest and Nether portal](docs/essentials.webp)

## License

This repository uses the [MIT License](LICENSE). The [Horizon-derived portions of Pulse](mods/pulse/mod/assets/pulse/licenses/notice.txt) retain their upstream license.
