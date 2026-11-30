# Controls and Oxide Settings

Checked against the local Beta 1.7.3 RetroMCP reference on 2026-11-12:
`GuiControls`, `GameSettings`, `GuiButton`, `GuiScreen`, and `lang/en_US.lang`
in the reference JAR. Reference sources/assets remain outside the tracked tree.

Controls now follows the Java screen's geometry in logical GUI pixels:

- Title centered at y=20; each key button is 70x20.
- Columns begin at floor(width/2)-155 and +5; labels begin 76 pixels to the right.
- Rows begin at floor(height/6), with 24-pixel spacing; labels use y+7.
- Vanilla order is Forward/Left, Back/Right, Jump/Sneak, Drop/Inventory,
  Open Chat/Toggle Fog. The existing saved key indices are unchanged.
- Key names follow the uppercase LWJGL presentation (W, SPACE, LSHIFT, etc.).
  A selected binding shows `> key <`, using its current key.
- Done is 200x20 at floor(width/2)-100, floor(height/6)+168.
- The title-menu dirt tint and in-world C0101010 to D0101010 background gradient
  match the reference. Button normal/hover text uses E0E0E0/FFFFA0.

Custom Toggle flight/Flight speed bindings form the sixth row and Zoom occupies
the seventh. Open Chat defaults to T and Zoom defaults to Left Ctrl. Older
options that already use Left Ctrl keep their binding and receive Right Ctrl
for Zoom when it is available, or another free key.
The minimap's menu, zoom, large map and waypoint keys are bindings 13 to 16 in the
options file. They have their own Minimap Controls page in Minimap Settings, as
Controls has no room left below its seventh row.
The extra instructional footer and Reset Keys button were removed to match
Java's screen. Rebinding semantics remain Oxide's: Escape cancels capture and
conflicts swap.

Options contains its five standard option widgets and the world FOV slider.
FOV sits left of Difficulty and reads `FOV: Quake Pro` at 110 degrees.
Video Settings and Oxide Settings share the row at height/6+96. Controls and
Multiplayer Settings share the next row. All four buttons match the 150×20
option widgets. Done sits at height/6+168 in the minimum 320×240 GUI.

Video Settings and Oxide Settings are available from both the title menu and
the paused world. The first two rows of Video Settings hold Cloud Height,
Playermodel FOV and Brightness.
The buttons below them use the same 24-pixel row spacing as the sliders and
other settings screens. Performance... sits under Playermodel FOV, beside
Brightness. The row above the centered Done holds the debug-only Shaders...
on the left and the renderer notices on the right.

- Cloud Height adjusts the layer from 108 to 256 blocks and defaults to 108.
- Playermodel FOV adjusts the first-person hand view from 30 to 110 degrees
  and defaults to 70.
- Brightness works as in later Minecraft releases: it lifts the light the
  world is drawn with, blending each light level toward `1 - (1 - light)^4`.
  It runs from Moody (0, the default, Beta's unchanged lighting) through +N%
  to Bright (100) and saves as `gamma`. Terrain, entities, particles and the
  held item brighten; the sky, fog, menus, HUD and minimap do not, and the
  simulation still reads Beta's light levels.
- Smooth Zoom eases mouse-driven camera movement while holding Zoom and
  defaults to ON. Scroll while holding Zoom to adjust magnification.
  See [camera zoom](POSE_CAMERA_AND_TRANSPARENCY.md#camera-zoom).

Oxide Settings includes these saved toggles:

- F3 Watermark defaults to ON for old option files and saves as `debug_watermark`.
  OFF removes ` (Rust)` from the first F3 line, keeping `Minecraft Beta 1.7.3`
  (or the joined server's version, `Alpha 1.2.6` or `Beta 1.1_02`).
  FPS, chunk updates, the remaining diagnostic lines and the graph stay visible.

Oxide Settings fills three rows: Logo beside **Edit 3D Logo Text...**,
**Minimap Settings...** beside **HowManyItems...**, then F3 Watermark beside
**Credits...**.

**HowManyItems...**, beside Minimap Settings, opens the HowManyItems options.
The overlay's own gear button opens the same screen. See
[HowManyItems and SinglePlayerCommands](HOWMANYITEMS_AND_SPC.md).

Multiplayer Settings groups chat preferences and player appearance in two
sections. Chat Scale and the other chat controls are described in
[chat links and scrolling](CHAT_LINKS_AND_SCROLLING.md). Clear Skin/Cloak Cache
clears saved appearances and reloads active players. Show OSM Cosmetics
defaults to ON and uses the existing `disable_osm_cosmetics` preference.
Turning it off reloads Mojang/default appearances and disables Hydra cosmetics
and classic walking.

The title-screen version text is unaffected. VSync remains available in Video
Settings. On Linux OpenGL it changes the EGL swap interval immediately.
VSync OFF uses interval 0 when available, with FIFO as the fallback.
Performance sits in the last row of the Video Settings grid. It contains the
**F3 Performance Panel** toggle, which defaults to OFF
and saves as `debug_performance`. ON adds the right-hand panel and enables the
Shift+F3 phase breakdown. See [in-game profiling](PERFORMANCE.md#in-game-profiling-f3-panel).
Each Performance control describes itself and its effect on the frame rate
while the pointer is over it.

The saved Renderer selector sits beside Smooth Zoom and cycles Auto/Vulkan/DX12/OpenGL on
Windows, Auto/Vulkan/OpenGL on Linux, and Auto/Metal on macOS. It offers only
backends compiled into the build. A saved choice the build lacks, such as
Vulkan in a macOS options file, loads as Auto. If the saved choice cannot open
a GPU, the launch continues with Auto and saves Auto. **Restart required**
appears in the row above Done while the saved choice differs from the choice
loaded at startup. The same area shows any `--graphics-backend` override for
the current launch. Auto retains platform fallback and honors `WGPU_BACKEND`.
An interrupted Vulkan startup makes the next normal launch skip Vulkan without
changing the saved choice. A launch with `--graphics-backend vulkan` can retry
Vulkan and restore normal selection after a second of successful presentation.
F3 shows the active backend.

On Windows, an isolated launch terminated during Vulkan startup recovered on
DX12 with Vulkan still saved. OpenGL and an explicit Vulkan retry also
presented successfully. The retry cleared the recovery marker.

Regression coverage checks Java-derived button geometry/order at even and odd
GUI sizes, binding capture labels/hit bounds, minimum-size menu overlap,
navigation from title and pause, FOV dragging, and saved settings. The ignored
GPU regression `requested_vanilla_ui_and_mob_regressions` captures Controls,
Options, Oxide Settings, Video Settings, Performance, and F3 with/without its
watermark under `.local/screenshots/vanilla-parity/`.

Validation on 2026-11-12: workspace tests passed (367); the final focused menu
run passed (17). GPU checks passed 50/51, including the requested menu/F3
captures, which were visually inspected. The entity-camera retained/rebuilt mesh
comparison failed again in isolation; its world/entity rendering path is unchanged
by this UI patch. Formatting and strict Clippy remain blocked by existing
repository findings; every Clippy diagnostic source line was checked against HEAD
and was unchanged.

## Main-menu logos

Oxide Settings has one persistent Logo selector: Original PNG (the default for
new and existing option files), Classic 3D, and Oxide PNG. Original PNG uses the
active `title/mclogo.png`, including resource-pack overrides. The two 155x44
sections at (0,0) and (0,45), centered with width/2-137 at y=30, were checked
against the local RetroMCP `GuiMainMenu.drawScreen` on 2026-11-15.

Classic 3D keeps the stone block renderer and its shadow/brightening passes.
The text `Minecraft` reproduces the previous exact 38-column bitmap, including
its proportional M/I/N widths, spacing, projection and stone shading.
Edit 3D Logo Text opens a live preview and editable field, initially `oxide`.
Letters (rendered uppercase), digits, spaces and `- . ! ?` are supported, up to
20 characters. Long text scales to fit; empty text falls back to `oxide`.
Save/Enter persists the text; Cancel/Escape discards edits and returns to Oxide
Settings. The editor preserves the paused world when opened in-game.

Oxide PNG displays the user-supplied `assets/oxide-logo.png` with transparency
and its 3:1 aspect ratio at 168x56 logical pixels, centered at y=24. This is about
27% larger than the initial 132x44 version, giving the shorter word more presence
while retaining space above the menu buttons. It is embedded separately from original game resources
and remains available when changing texture packs. Its runtime texture is bounded
to the UI's base resolution; the uploaded source remains intact.

`menu_logo` and JSON-quoted `classic_logo_text` are stored in Oxide's options,
without modifying the Java installation. Unknown logo values fall back to
Original PNG; unsupported/oversized saved text is filtered and bounded on load.
Focused settings/menu tests cover migration, cycling, editing, cancellation,
minimum-size layout and title/pause navigation. The ignored GPU test
`main_menu_logo_choices` captures all logo choices, custom text, Oxide Settings
and the editor under `.local/screenshots/menu-logos/`.

Logo validation on 2026-11-15: workspace tests passed (408; 80 ignored).
Focused menu/settings tests and the logo GPU
capture pass, including the original PNG sizing check and exact previous
Minecraft bitmap. Captures were visually inspected. The full renderer GPU suite
passed 56/57; the existing entity-camera retained/rebuilt mesh comparison failed
again. Repository formatting and strict Clippy remain blocked by existing issues.

## Game controllers

An Oxide addition for the native builds (`app/gamepad`), read through gilrs on Windows
and Linux and through Apple's GameController on macOS, where gilrs sees a USB Xbox pad
with no buttons or sticks. The layout, dead zones and speeds follow the C++ port's `PadInput`. Actions use the
player's own key bindings; the controller's buttons cannot be rebound yet.

| Control | In the world | In a screen |
| --- | --- | --- |
| Left stick | Walk, slower when tilted less | Move the pointer |
| Right stick | Look | Move the pointer |
| RT / LT | Mine or attack / place or use | |
| A | Jump | Left click |
| B | Drop item | Escape |
| X | Inventory | Right click |
| Y | Inventory | Shift-click the slot under the pointer |
| LB / RB | Hotbar left / right | Mouse wheel |
| Start | Pause | Escape |
| Back | Chat | |
| Left stick click | F5 | |
| Right stick click | Sneak on or off | |
| D-pad | Up F3, down F1, left F2, right zoom (held) | Step between buttons or slots |

In chat the d-pad is the arrow keys, either stick scrolls, LT and RT page, Y sends
the line and B closes it. Text still needs a keyboard.

The look speed is 1500 mouse pixels a second at full travel, scaled by Sensitivity
and Invert Mouse. The pointer stays the controller's until the mouse moves; on
Wayland the system cursor does not follow it. There is no rumble. Walking is analog,
where the port's stick holds the movement keys.
