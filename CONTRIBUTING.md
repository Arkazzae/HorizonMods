# Contributing to HorizonMods

Use English for documentation, code, commits and PR titles. Keep player-facing
text in both English and Polish. Follow the [build instructions](README.md#build-from-source)
and enable the local commit hook after cloning.

```sh
git config --local core.hooksPath .githooks
```

## Repository layout

| Path | Contents |
| --- | --- |
| `mods/<id>/mod/` | Rust code, the `horizon-mod.toml` manifest and game resources |
| `mods/<id>/design/` | Source data, asset generators and model tests for mods that use them |
| `resourcepacks/` | Action keyframes and helpers for the optional client packs built by `tools/resourcepacks` |
| `shared/` | Sources used by several mods. Build scripts copy the required Rust files into each package. |
| `tools/<id>` | Build and test commands for one mod |
| `tools/banners/` | Generator for the README banners in `docs/banners/` |
| `wiki/` | Generator of the wiki for players and its Polish text, built by `tools/wiki` |
| `docs/` | Screenshots, banners and supporting data for the guides |
| `deprecated/` | Mods that are no longer built or updated. Leave them as they are. |
| `dist/` | Local build output ignored by Git |

When a mod gains something from another one, add the pair to `shared/companions.rs`
in both languages. The game lists it under **Works with** and in the pop-up.

`shared/achievements/catalog.mjs` lists the achievements of all mods in both
languages. Every build writes the mod's share into its resources. Award one with
`achievements::earn`, one step of it with `achievements::step`, or leave it to a
trigger of the game with `when`.

`tools/wiki` builds the wiki for players into `dist/wiki/`. English guides come
from each mod's README, recipes and creatures from its resources. The Polish
guides are in `wiki/pl/`. After a change to a README, `tools/wiki stale` lists
the sections that need a new translation. Vanilla items are drawn from a local
copy of the game, so keep the built pages out of Git.

After a push to `main`, GitHub builds the wiki by itself and publishes it at
<https://arkazzae.github.io/HorizonModsDevelopment/>.

## Before opening a PR

- Edit the generator or its inputs. Check the mod's `.gitignore` for files
  that the build replaces. Keep generated files and local previews out of Git.
- Use the pinned Horizon SDK. Write shaders from scratch or work from the
  shaders in this repository. Leave third-party shader packs closed.
- For a bug fix, test the behavior that failed. For generated assets, check
  for problems such as missing textures or invalid UVs. Avoid hardcoding
  catalog sizes, colors or the exact positions of decorative parts.
- Run `tools/<id> pack` and `tools/<id> test` from the repository root for
  each affected mod. Include consumers of changed shared files. See each
  mod's README for extra checks.
- Review `git status --short` and `git diff --check`. Remove unused code,
  placeholder text and unrelated formatting. Explain constraints where
  someone changing the code will need them.
- Describe the player-visible change, how to reproduce it and what you tested.
  Mark anything you could not verify in the game. For graphics, compare the
  same seed, position, time and graphics settings. Include measurements,
  hardware and resolution for performance claims.

## Commits

Keep one change and its regression test together. Use `type(scope): subject`,
up to 72 characters, with the mod ID as the scope, a lowercase verb and no
final period. For example, `fix(skyreach): dim lamps under water`.
Use your own identity. Leave tool signatures and generated-by lines out of
commits and PRs.
