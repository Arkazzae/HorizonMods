# Better Perspective

Client-side free look, movement and food animations for Horizon. The
mod runs on its own. Install [Food & Festivities](../christmasfestivities)
on the host and clients to add the holiday meals.

![Third-person view of a player drinking hot cocoa by the fireplace](../../docs/betterperspective.webp)

*Captured in Horizon with [Skyreach](../skyreach) and [Furniture & Decor](../christmasdecor).*

## Controls

- Press **F5** for third person. Rotate the camera with the mouse. Move
  with **WASD** or diagonal combinations. The player turns into the walk
  while the camera keeps its heading.
- Hold **Left Alt** for a temporary orbit from first person. Release to
  restore first person. Rebind this key in Controls.
- Hold **Left Alt** and scroll to change the distance from 1.5 to 6 blocks.
  Scrolling alone selects hotbar slots. The camera pulls in near walls.
- Attack, mine or place a block to face the camera direction. Eating and
  drinking leave the view free. The server still determines reach.

In **Options → Mods → Better Perspective → Config**, switch the free
camera or meal animations on and off. **Camera sway** defaults to 35%.
Set it to 0 for a steady view. It varies camera roll and distance with
time and movement speed. The center ray stays fixed. Settings are saved
in `config/betterperspective/client.toml` after joining a world.

## Food and drinks

In first person the player's own skin holds the food. Snacks have three
bites. Drinks tilt and empty, bowls use both hands and the free hand
picks food off a plate. Timing follows the active item's use duration.
In third person the local player's head, arms and elbows follow the
meal. The held model stays whole in third person.

| First person | Third person |
| --- | --- |
| ![Both hands holding a bowl of borscht in the kitchen](../../docs/betterperspective-borscht.webp) | ![A player lifting a dumpling from a plate to their mouth](../../docs/betterperspective-pierogi.webp) |

The mod recognizes 43 vanilla items, 26 from Food & Festivities and all
29 edible [Angler](../angler) catches. Each catch keeps its Angler shape
and markings through three bites. Angler owns the held models of vanilla fish.
Cake stays a placed block. Drinkable potions share a blue bottle in
first person and keep the game's tint in third person. Other vanilla
food and drink models use a third-person display override. Inventory
and ground views reference the original item models. Resource packs
that replace the same item definitions can affect this selection.
The animation switch controls hand and body motion. The third-person
models remain part of the resource pack.

## Feeding and equipment

Use food on a compatible animal in [Christmas Friends & Foes](../christmasfriends)
or [Snowbound](../snowbound) to extend the hand towards it. Use the same gesture to fit a harness,
saddle or muskox pack, catch a jellyfish or glowing fish in a water bucket,
or attach a glowing lure to a boat. A whistle or echo horn lifts to the mouth.
The hand lowers to place a sled, raptor egg or vine rope and to release a
bucketed creature. These gestures follow the
local player in first and third person and share the meal animation toggle.
They show an attempt. The server still checks ownership, distance and feeding
cooldowns. No companion mod is required for the vanilla animations.

## Build and test

Use Minecraft 26.4.1 on Horizon nightly-2026-12-25-0342a42, Rust 1.99.1,
cargo-horizon-mod and Node.js 24 or newer. From the repository root run

```sh
node --test mods/betterperspective/design/fish.test.mjs
tools/betterperspective test
tools/betterperspective pack
```

The build reads the shared food designs directly. It samples the browser
curves into 61 poses per item and generates standalone models and textures.
Both commands check the archive and run the Rust tests. The second copies
the package to `dist/betterperspective.hmod`. Install on the client only.

[Build the side-by-side preview](../christmasfestivities#build-the-preview)
to compare motion in the browser.
