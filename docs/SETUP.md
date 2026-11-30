# Development setup

Use a current stable Rust toolchain with edition 2024 support. Windows builds
need the MSVC linker/SDK and use DirectX 12 first, with Vulkan fallback. Linux
builds need the ALSA and udev development headers (`libasound2-dev` and
`libudev-dev` on Debian/Ubuntu), along with a working Vulkan graphics driver.
The checked-in Cargo.lock records dependencies. No server source checkout,
Minecraft JAR, Java installation, or game assets are required to compile Oxide.

```bash
cargo check --locked --workspace
cargo fmt -p oxide-client -- --check
cargo test --locked --workspace --all-targets
cargo clippy --locked -p oxide-client --all-targets --no-deps -- -D warnings
```

Run the independent client against your Beta 1.7.3 offline-mode server:

```bash
cargo run --locked -p oxide-client -- --server 127.0.0.1:25565 --username Oxide_Explorer --assets /path/to/beta-client.jar
```

Textures are embedded by default; `--preview-colors` selects development colors.
A Beta game directory, JAR, ZIP, terrain.png, or enabled MultiMC instance may be selected.
You can store the resource path in ignored `.local/assets-path.txt` or use
`OXIDE_ASSETS`. Sounds use `--sounds /path/to/legacy/resources`; use `--mute` for
no audio. Without `--sounds`, a bundled `audio/resources` folder or a local game
installation is used; if neither has sounds, the native client downloads them once
from `http://resourceproxy.pymcl.net/MinecraftResources/` into `audio/resources`
in its data folder and resumes an interrupted download on the next launch.
Local game installations are read only. Windows stores client data in
`%LOCALAPPDATA%\OxideClient`; texture replacement is documented in
[embedded textures](../assets/README.md).

Arm swings use Beta's eight-tick (0.4 second) timing. Mining progress updates
separately at 20 Hz. See [README controls](../README.md#controls).

With no server, the client opens the title screen. Choose Multiplayer to enter
an address/username and connect. Singleplayer, Options and Texture Packs remain
disabled. Use `--entity-preview` for a model gallery or `--snapshot path.png` for a
windowless rendering check.

For live integration testing, provide your own Beta Java server JAR:

```bash
scripts/start-test-server.sh /path/to/minecraft_server.jar
```

PowerShell: `./scripts/Start-TestServer.ps1 -Jar /path/to/minecraft_server.jar`.
The launcher uses `.local/vanilla-test`, loopback port 25566, and an offline-mode
disposable world. Existing configuration in that directory is preserved. Stop
with the Java server console's `stop` command. Your actual server directory is
not a test fixture and is never needed by the launcher.

```bash
OXIDE_TEST_SERVER=127.0.0.1:25566 cargo test --locked -p oxide-client vanilla_interaction_roundtrip -- --ignored --nocapture
OXIDE_TEST_ASSETS=/path/to/beta-client.jar cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1
```

The live fixture needs console-given items; instructions are in
[interaction checks](INTERACTIONS.md#checks). GPU checks produce images under
`.local/screenshots`. Audio-device absence is nonfatal at runtime.

The optional upstream repositories in `upstreams.lock.json` are historical
research references only. `Get-Upstreams.ps1` can restore them for research;
Oxide does not link their crates or require a Rust server to join Java servers.
See [compatibility and reference extraction](BETA_COMPATIBILITY.md).
