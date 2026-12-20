# Notes for AI agents

- **Making or changing presets** (`.crankup` files, factory tones in `shared/catalog.xml`): follow
  [`skills/crankup-presets/SKILL.md`](skills/crankup-presets/SKILL.md). Check and measure every
  preset with its tool before handing it over.
- Factory tones never carry song titles or artist names.
- The 3.0 app is `desktop/` (Rust, drawn with Rune); the DSP engine is `engine/` (C++17), shared
  with the 2.x apps in `windows/` and `macos/`. `shared/catalog.xml` is the one list of effects,
  controls and factory tones: effect kinds are stored in presets and never change order.
- Try the app on a separate session with `cargo run -- --data-folder /tmp/crankup`, never on the
  player's own settings.
