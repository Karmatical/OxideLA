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
  and optional auto login.
- **Singleplayer** with Beta world generation, mobs, redstone, pistons, the
  Nether and McRegion saves. Java Beta worlds can be
  imported.
- **Built-in mods:** Rei's Minimap, HowManyItems and SinglePlayerCommands.
- **Texture packs**, including HD packs.
- **Skins and cloaks**, including slim (Alex) skins.
- **Performance options**, zoom, FOV and brightness sliders, and an F3
  performance panel.
- **Windows, Linux and macOS** on DirectX 12, Vulkan, Metal or OpenGL, plus a
  web build with touch controls.

## Download

Ready-made builds for Windows, Linux and macOS are on the
[releases page](https://github.com/OldSchoolMinecraft/Oxide/releases).

## Build from source

You need a current stable [Rust toolchain](https://rustup.rs) with edition 2024 support.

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

Keys can be changed under **Options > Controls**. Game controllers work too.
The **Sensitivity** slider under **Options** matches Beta 1.7.3 Java's mouse
look curve and ranges from **\*yawn\*** to **HYPERSPEED!!!**.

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

