# Web build

Oxide also builds for the browser as WebAssembly and draws with WebGPU. The page asks for
the player's own Minecraft Beta 1.7.3 client jar; no Minecraft textures, sounds or other
game files are part of the build. Native builds are unchanged: web code is behind
`cfg(target_arch = "wasm32")`.

## Building

Install the target and the `wasm-bindgen` command at the version in `Cargo.lock`
(0.2.130 at the time of writing; the scripts check it):

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

Then build into `target/web`:

```powershell
.\scripts\Build-Web.ps1            # build
.\scripts\Build-Web.ps1 -Serve     # build, then serve on http://127.0.0.1:8080/
```

```bash
./scripts/build-web.sh             # build
./scripts/build-web.sh --serve     # build, then serve on http://127.0.0.1:8080/
```

The scripts run `cargo build --release --locked -p oxide-client --target wasm32-unknown-unknown`,
then `wasm-bindgen --target web` into `target/web/pkg`, and copy `web/index.html` beside it.

## Serving

`target/web` is a static site: `index.html` and `pkg/`. Any static file server works.
Browsers only offer WebGPU to secure pages, so serve it on `localhost` or over HTTPS.
The serve option uses Python's `http.server` bound to 127.0.0.1. It needs a browser with
WebGPU, such as a current Chrome or Edge. Without WebGPU the page says so, and there is
no WebGL fallback.

## The jar

On the page, choose a Beta 1.7.3 client jar (for example
`.minecraft/versions/b1.7.3/b1.7.3.jar`) and a player name, then press **Play**. The jar
is read in the browser and never uploaded. Its textures, font and splash texts are used
as the native build uses its own. With **Keep the jar in this browser** ticked, the jar
is stored in the page's IndexedDB so the next visit can start without choosing it again.
**Forget the kept jar** removes it.

## Saves and settings

Worlds, settings, statistics, server lists and the HowManyItems and SinglePlayerCommands
files are kept in an in-memory file tree (`src/fs/memory.rs`). Changed files are copied
to the page's IndexedDB at most every two seconds and when the page is hidden. They are
restored before the game starts. They belong to that browser and that site's address.
A world writes its own files when it saves, so use **Save and quit to title** before
closing the tab.

## Multiplayer and the WebSocket bridge

A browser cannot open TCP connections, so **a WebSocket bridge is required** to play on a
server. The bridge accepts a WebSocket and passes its bytes unchanged to the server's TCP
port. Any standard websockify-style bridge works, for example:

```bash
pip install websockify
websockify 127.0.0.1:25566 127.0.0.1:25565   # bridge on 25566 for a server on 25565
```

Give the bridge's address, not the server's, in **Multiplayer > Direct Connect** or in
the page's **Server through a WebSocket bridge** field. That field fills in Direct Connect
on a phone, which has no keyboard for the game's text fields. A page served over http
connects with `ws://`. Over https it uses `wss://`, so the bridge needs TLS
(websockify's `--cert`). Servers in the list, featured ones included, are reached the same way:
their address must be a bridge. As natively, only offline-mode servers can be joined.

## Touch controls

The controls appear with the first touch and hide as soon as the mouse is used, so a
desktop browser keeps mouse and keyboard (click the game to lock the pointer for looking).

| Where | What |
| --- | --- |
| Left half of the screen | Movement stick: put a finger down anywhere and drag; eight directions |
| Right half of the screen | Drag to look |
| Hotbar | Tap a slot to select it |
| **Mine** (right cluster) | Hold to break blocks or attack |
| **Use** | Place or use; hold to eat or draw a bow |
| **Jump** | Hold to jump or swim up |
| **Sneak** | Tap to start or stop sneaking |
| **Pause** (top left) | The game menu (Escape) |
| **Inventory** (top left) | The inventory (E); shows **Close** while a container or HowManyItems is open |
| Menus, inventory and containers | One finger is the mouse: tap to click, drag to move items |

Touch look uses the mouse sensitivity and invert settings.

## What differs on the web

- **No threads.** Chunk meshing, world saving and singleplayer generation run on the
  game thread with a per-frame time budget, so terrain streams in more slowly than
  natively. One-off jobs, such as opening a world, run just after the loading screen is drawn.
  The minimap draws on the game thread.
- **No audio.** Beta's sounds and music are not in the client jar, and the web build has
  no resources directory to read them from, so the game is silent.
- **No text entry on phones.** The game draws its own text fields and the browser shows no
  on-screen keyboard for them, so chat, signs, commands and renaming need a keyboard. New
  worlds use the default name.
- **Not available:** texture packs and world import (no file system to read them from),
  the Legacy Tracker server catalogue, skin and cape downloads (players have the jar's
  default skin), the Hydra flight lookup, singleplayer through a vanilla server jar,
  benchmarks and snapshots, and the system clipboard (copy and paste work inside the game only).
- **Leaving a server by closing the tab** drops the connection, which the server reports
  as end of stream; **Disconnect** sends the quit packet as natively.
- Errors that stop the game are shown on the page instead of a terminal.
