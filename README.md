# PALZzzyy Company v0.2

A playable Rust + Macroquad prototype for a space exploration, alien-sample collection, food-processing and trading game.

## Implemented in this source version
- Main menu and expedition gameplay screen.
- Six selectable destinations: Mars, Venus, Mercury, Titan, Neptune and Uranus.
- Planet unlocks purchased with Galactic Credits.
- Basic top-down exploration, alien patrol and proximity danger.
- Collectible alien samples, health and oxygen meters.
- Flashlight toggle (`F`) and scanner pulse (`Q`).
- Inventory and item counts.
- Marketplace: sell collected/processed goods and buy a basic protective suit.
- Ship food processor with two recipes.
- Timed VIP alien contract; if it expires, 50% of current credits are deducted once.
- JSON save/load.
- Keyboard controls and on-screen touch UI elements.

## Controls
- `W A S D` or arrow keys: move
- `Left Shift`: sprint
- `E`: interact / collect
- `F`: flashlight
- `Q`: scanner pulse
- `I`: inventory
- `M`: marketplace
- `K`: food processor
- `C`: VIP contract
- `P`: planet select
- `Esc`: pause / return to menu

## Run on desktop
Install Rust from https://rustup.rs, then:
```bash
cargo run
```

Check source:
```bash
cargo fmt --check
cargo check
cargo test
```

## Android
This repository includes an Android build workflow as a starting point. Android packaging depends on the installed Rust Android targets, Android SDK/NDK and the Macroquad packaging toolchain. Review `.github/workflows/build.yml` and the current Macroquad Android documentation before release signing. The workflow is not a claim that a signed Play Store APK has been produced.

## Important scope notes
This is an expanded playable prototype, not a finished commercial release. The six destinations currently share the same core arena layout with different color palettes. Touch movement uses the on-screen directional pad; Android device testing is still required to validate touch behavior across screen sizes. Multiplayer online/LAN, full 3D first-person rendering, advanced alien behaviors, complete cooking machinery, audio, original sprite sheets, and production-grade balancing are not yet implemented.

No APK is included in this source archive. Build and test it in a Rust/Android environment before distributing it.
