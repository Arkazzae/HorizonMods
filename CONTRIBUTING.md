# Contributing to MinecraftMods

Use English for code, commits and PR titles. Keep player text in both English
and Polish. Run `git config --local core.hooksPath .githooks` after cloning.

Use `type(scope): subject`, up to 72 characters, a lowercase verb and no final
period. Use the mod name for the scope. For example, `fix(skyreach): dim lamps under water`.
Keep one change per commit and include the regression test. Use your own identity.
Leave tool signatures and generated-by lines out of commits and PRs.

## Before opening a PR

- Say what changed for the player, how to reproduce it and what you tested.
  For graphics, compare the same seed, position, time and graphics settings.
- Give numbers for performance claims, including the hardware and resolution.
  Mark anything you could not verify in the game.
- Delete unused code, speculative options, wrapper layers with no second use,
  placeholder text and comments that repeat the code. Explain a constraint once,
  where someone changing the code needs to see it.
- Keep generated files out of source control. Change the generator and test
  the resulting package. Keep unrelated formatting out of the diff.
- Use the pinned Horizon SDK. Write shaders from scratch or work from the
  shaders in this repository. Leave third-party shader packs closed.
