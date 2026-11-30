<p align="center">
  <img src="assets/oxide-logo.png" alt="Oxide" width="420">
</p>

##
A native Rust client for **Minecraft Beta 1.7.3**, that aims to look and play like the original, with some QoL improvements.

<p align="center">
  <img src="docs/images/main-menu.png" alt="The main menu" width="1040">
  <br>
  <img src="docs/images/gameplay.png" alt="In-game" width="1040">
  <br>
  <img src="docs/images/gameplay-beta-11_02.png" alt="In-game" width="1040">
</p>

## Features

- **Multiplayer** on Beta 1.7.3, 1.1_02 & Alpha 1.2.6 servers, with a server browser, saved servers
  and optional [auto login](docs/AUTO_LOGIN.md).
- **Singleplayer** with Beta world generation, mobs, redstone, pistons, the
  Nether and McRegion saves. Java Beta worlds can be
  [imported](docs/SINGLEPLAYER.md#java-beta-world-imports).
- **Built-in mods:** Rei's Minimap, HowManyItems and SinglePlayerCommands
  ([details](docs/HOWMANYITEMS_AND_SPC.md)).
- **Texture packs**, including HD packs ([details](docs/TEXTURE_PACKS.md)).
- **Skins and cloaks**, including slim (Alex) skins.
- **Performance options**, zoom, FOV and brightness sliders, and an F3
  performance panel ([details](docs/PERFORMANCE.md)).
- **Windows, Linux and macOS** on DirectX 12, Vulkan, Metal or OpenGL, plus a
  [web build](docs/WEB.md) with touch controls.

## Download

Ready-made builds for Windows, Linux and macOS are on the
[releases page](https://github.com/OldSchoolMinecraft/Oxide/releases).

## Build from source

You need a current stable [Rust toolchain](https://rustup.rs). See
[setup](docs/SETUP.md) for the per-platform requirements.

```bash
cargo run --release --locked -p oxide-client
```

This opens the main menu. Useful options:

| Option | What it does |
| --- | --- |
| `--username Name` | Sets your player name (default `Oxide_Explorer`) |
| `--server host:port` | Joins a server directly |
| `--graphics-backend vulkan` | Picks `auto`, `vulkan`, `dx12`, `opengl` or `metal` |
| `--assets path` | Uses textures from a Beta game folder, JAR or ZIP |
| `--sounds path` | Uses sounds from a legacy `resources` folder |
| `--mute` | Turns sound off |
| `--offline` | Never downloads textures or sounds |

The default textures are not in the source tree either: the client downloads them
once (about 450 KB) into its data folder and shows them as the "Default" texture pack.
Without a connection, or with `--offline`, it asks you to add a texture pack instead.
Sounds and music are not included in the source tree;
the client looks for them beside the executable and in your existing Minecraft
installation. If it finds none, it downloads them once (about 26 MB) into its data
folder, and they play as they arrive.

## Controls

| Key | Action |
| --- | --- |
| WASD, Space, Shift | Move, jump, sneak |
| Left / right mouse | Mine or attack / place or use |
| 1–9, mouse wheel | Select hotbar slot |
| E, Q | Inventory, drop item |
| T, / | Chat, command |
| Left Ctrl | Zoom |
| M, X, C | Minimap settings, large map, add waypoint |
| O, R, U | Item list, recipes, uses (in a container) |
| F1, F2, F3, F5 | Hide HUD, screenshot, debug screen, camera view |

Keys can be changed under **Options > Controls**. Game controllers work too
([layout](docs/CONTROLS_AND_OXIDE_SETTINGS.md#game-controllers)).

## Documentation

- [Architecture](docs/ARCHITECTURE.md): how the source is laid out
- [Setup](docs/SETUP.md): building and development tools
- [Beta compatibility](docs/BETA_COMPATIBILITY.md): what matches Beta 1.7.3 and what doesn't
- [Releasing](docs/RELEASING.md): building release packages
- More notes on specific features are in [`docs/`](docs)

## Development checks

```bash
cargo fmt -p oxide-client -- --check
cargo test --locked --workspace --all-targets
cargo clippy --locked -p oxide-client --all-targets --no-deps -- -D warnings
```

## Credits

Oxide Client is not affiliated with Mojang or Microsoft. In-game credits for
contributors, Rei's Minimap, Minecraft and its music are under
**Options > Oxide Settings > Credits**.

> [!NOTE]
> Development is AI-assisted, but the final product is reviewed and tested by experienced human programmers.

