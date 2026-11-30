# Beta HUD and first-person view

Open Minimap Settings with **M** or through **Options > Oxide Settings**.
**Z** eases through 0.5x, 1x, 1.5x, 2x, 4x and 8x. **X** toggles the centered
large map. The **Minimap Controls** page in the hub rebinds these keys and **C**
(add waypoint) the way Controls does: click a row, press a key, and Escape
cancels. A key another action already uses swaps with it. The hub's shortcut line
and the map's menu hint name the current keys, and the menu key closes the hub.
Options files from before these keys could be bound keep an action that used
one of them; the minimap key then takes the first free key.
The surface map defaults to on and uses loaded terrain in singleplayer and
multiplayer. At 1x zoom the 64-GUI-pixel corner map samples a 128-block area.
A background thread redraws the map texture only when you walk near the edge of
the sampled area, or when loaded chunks in it or the sky darkness change (at
most every 300 ms). Standing still costs no map redraws.
Under **Minimap Options → Map scale**, **Match GUI** follows the game's GUI
scale and **Classic** uses half that scale rounded up. **Small**, **Medium**
and **Large** use fixed 2x, 3x and 4x display scales. The map shrinks to fit
smaller windows. All five modes keep the
same world coverage at a given zoom. Coordinates appear on one
line in X, Y, Z order, with a sign on X and Z.
Each loaded world column contributes one terrain texel. A background worker
updates the texture while the HUD scrolls and rotates it with the camera. The
centered large map samples a fixed 240-block area and fits the available window.
In the Nether, surface mode samples the ground below the player.
The hub holds the map toggle, layer, death point and Waypoints. **Minimap
Options** holds shape, location, orientation, scale, zoom, coordinates,
filtering, opacity and the menu hint. **Player indicator** picks Arrow, Chevron,
Diamond, Dot or Head Arrow for your marker on both maps. The arrow buttons cycle
through shapes and colours in either direction. The preview updates as you make
changes. Head Arrow keeps your skin head upright in a ring. A separate chevron
points outward along your heading, aligned with the centre of the head. It uses
the default skin while your skin loads. **Indicator colour** colours the ring
and chevron. The default is a red arrow. **Compass size**,
**Coordinate size** and **Menu hint size** each offer Small, Medium and Large. All three default
to Small. At high zoom, map filtering blends
across block edges over one screen pixel and keeps block interiors sharp.
**Surface Map Options** holds the terrain
settings, including relief, biome tint, world lighting, snow and water depth.
With **Water depth** enabled, shallow water is a muted blue and deeper columns
fade to navy. Turn it off for a uniform water color. Ice has a fixed pale blue
base color over land and water, with relief and lighting applied as usual.
Square maps have chamfered corners and round maps have a circular rim. Both
use Oxide's beveled frame.
Land colors use the active texture pack where a terrain tile is available.
Slime chunk highlighting uses the local world seed and is available in
singleplayer. The map is hidden with menus, the debug overlay, or F1.

**C** opens a waypoint name field for your current location. Minimap Settings
opens the paged Waypoints list for viewing and deleting saved points. Waypoints
are stored in waypoints.json under the client data directory, scoped by the save
folder or server and rendered in their own dimension. The surface map renders
offscreen waypoints along the edge and labels visible waypoints in the large map.
World markers show waypoint names and distance through terrain. Death waypoints
are optional and scoped to the current world and dimension.

Cave mode samples a weighted vertical band of ten blocks each way around the
player, based on Rei v1.8. **Entity Radar Options** controls players, animals,
monsters, slimes, squid, and entity headings. Players appear as skin heads,
including the outer head layer, with a default skin while their skin loads.
**Player head size** offers Small, Medium and Large. Radar markers fade by
height difference and use entities already tracked by the client.

Multiplayer radar defaults to other players' heads only. Rei welcome flags
determine the available categories and cave access. On servers that send no
flags, **Radar without server flags** is enabled by default and takes effect
after the ten-second welcome window. Cave mapping still requires a server grant.
Previously saved radar choices are preserved.

Rei v1.8 registers an in-game callback when running under ModLoader. The supplied
mod ZIP also includes a direct Java renderer hook that calls the same routine
without ModLoader. Oxide uses its native input and HUD paths for equivalent
behavior, with its own artwork and UI. Remaining differences include terrain
color and blend rules, some advanced rendering options, and the legacy waypoint
file format.

The main menu places Minecraft Beta 1.7.3 two GUI pixels from the top-left
corner. The Rust/client version appears at the bottom-left, and the affiliation
notice remains in the bottom-right corner.
Open **Options > Oxide Settings > Credits** for the Oxide contributors'
GitHub profiles and credits for Rei's Minimap, the original game and its music.
Click a contributor's name or URL to open their profile in your browser.
**Done** and **Escape** return to Oxide Settings.

The client now displays the Beta nine-slot hotbar, selected-slot frame, crosshair,
health hearts (including half hearts), damage flash, low-health jitter, and armor
icons when armor is equipped. In bed the screen darkens over five seconds and
lightens for half a second after waking (`GuiIngame`'s sleep fade). Item stacks have sprite/isometric block icons,
counts, and durability bars. There are no hunger or experience bars in Beta 1.7.3.

GUI textures come from `gui/gui.png`, `gui/icons.png`, `gui/items.png`, and
`font/default.png` in the configured installation, with enabled jar mods and
texture packs applied in the same order as terrain. Sprite coordinates and item
atlas indices were checked against the local Beta client bytecode. GUI scale
uses whole pixel factors while keeping at least a 320 x 240 logical viewport
when the window is large enough. Original development sprites are available
when game resources are missing.

## Controls

- Click inside the window to capture the mouse.
- Press 1-9 or scroll the mouse wheel to change the selected hotbar slot.
- Left click swings; holding it repeats Beta's eight-tick swing. Selection and
  swings are also sent to the connected server.
- F1 hides/shows the HUD and first-person hand. F2 screenshots include both.
- F5 cycles first person, rear third person, and front third person. The first-person
  hand is hidden in both third-person views; the local player remains visible.
- Q drops one selected item using the vanilla server command.
- E opens/closes the personal inventory. Craft in the 2x2 grid, pick up the result,
  and place armor in the four dedicated slots. Workbenches use a 3x3 grid.
- T opens chat; / starts a command; Enter submits and Esc cancels. Up/Down recall
  sent messages, wheel/Page Up/Page Down scroll the log, and Ctrl+A selects text.
  Home/End, Left/Right, Delete and Backspace edit input.
- Esc closes a container or opens the pause menu, clearing held input. Back to
  game, Disconnect, Options, Achievements and Statistics are enabled.
- The world list, Create New World, Rename World, the delete question, Statistics and
  Achievements follow Beta's screens (`menus.rs`): the scrolling list with its dirt
  bands, shadows, scroll bar and double click; worlds ordered by last play and saved in
  a folder named after them; the General, Blocks and Items tabs with sortable columns;
  and the draggable achievement map. Not Beta: the mouse wheel also scrolls the lists.
  Only blocks mined and items crafted are counted so far, so "Times Used" and "Times
  Depleted" stay at zero.

Health comes from protocol 14 packet 8. Player window 0 contents and slot updates
come from packets 104/103; slots 36-44 are the hotbar, 5-8 are armor. Empty slots
remain empty. Cursor updates and other container windows do not overwrite the
player hotbar. Server-selected slots (packet 16) are reflected locally. Selection
sends packet 16, and swinging sends packet 18 with the local entity ID. Offline
previews start with 20 health and an empty inventory.

The empty hand uses the local `mob/char.png` skin. Its classic 4 x 12 x 4 arm
and empty-hand transforms were checked against the local renderer bytecode.
The hand follows the camera's walking motion and uses Beta's eight-tick swing.
Item changes lower and raise the hand. Selected
blocks use baseline cubes; sprite items use Beta's pixel-strip extrusion and
first-person transforms. The shader's material selector is flat so perspective
interpolation cannot select a different texture sheet. Hand
projection and depth are separate from world geometry, and the HUD draws last.
The entity model gallery omits these overlays.

## Scope and verification

The inventory character uses the local downloaded skin and the same legacy,
modern and slim geometry as world players. Its body, head and vertical tilt
follow the cursor with `GuiInventory`'s original arctangent transforms. Armor
follows the portrait's head and body. It is the player itself, so it walks,
swings, sneaks and holds the held item as the player does. See [camera and inventory
verification](CAMERA_AND_INVENTORY.md) for the source details and GPU checks.

Container headings use Beta's plain `FontRenderer.drawString` path, without a
drop shadow, in colour `0x404040`. The personal crafting, workbench and furnace
heading offsets follow `GuiInventory`, `GuiCrafting` and `GuiFurnace` in RetroMCP.
Stack counts and ordinary HUD/menu text retain their shadows.

Full-cube item icons use the `RenderItem.drawItemIntoGui` transform: scale 10,
X rotation 210 degrees, combined Y rotation -45 degrees, reversed Z and the
original centering translations. Their projected size is approximately
14.142 x 15.731 logical GUI pixels, replacing the former 12 x 13 approximation.
Hotbar, inventory and cursor items share this path. These values are derived
from the local RetroMCP source; the existing HUD and inventory GPU captures
were rerun with wool, planks and cobblestone for review.

Icon faces are lit like Beta's GUI, not with world face shades. GuiIngame and
GuiContainer turn `RenderHelper.enableStandardItemLighting` 120 degrees about X:
0.4 ambient plus 0.6 from each of the two lights. Normals go through Beta's
`Tessellator.setNormal` byte packing: X is scaled by 128, so +1 wraps to -128,
and Beta lights the right-hand +X face as if it faced -X. On a cube that gives
the top 1.0, the left (+Z) side 0.743 and the right (+X) side 0.500 (previously
1.0, 0.8 and 0.6). The rotation and packing were read from the b1.7.3 client
bytecode; the user confirmed the darker right side against vanilla.

Walking arm sway uses Beta's distance cadence: horizontal movement multiplied
by 0.6 and then PI radians, giving one lateral cycle per 10/3 blocks. The earlier
five-radians-per-block approximation cycled about 2.65 times too fast. Sway
strength remains smoothed, and the attack presets are independent. See
[reference findings](RETROMCP_REFERENCE.md) for the original methods.

The main menu, multiplayer connection screen, pause menu, chat, personal inventory,
crafting and server containers are functional. Inventory uses the vanilla panels
and slot positions, with a skinned paper doll and equipped armor. The doll is
lit by `GuiInventory`'s lights (RenderHelper's turned 135° about Y, so its front
is dimmer than its sides) and drawn without a depth buffer: faces turned away are
dropped and the rest go box by box, far to near, armour and outer layers after
the box they wrap; a flat held item goes as one piece, its face last. Slots support
left/right clicks and Shift transfers; automatic drag distribution and tooltips
remain future work. Recipe results/ingredient consumption commit only after a
server transaction accepts the click. One click can be pending at a time. Health display does not add local survival/damage logic.
Swimming/air bubbles, exact camera bob/hurt effects, lighting on the hand, special
held-item models (including maps), and complete vanilla animation parity remain
pending. UI texture normalization currently reduces high-resolution GUI packs
to the original sprite resolution.

CPU checks cover slot mapping, cursor/container isolation, scroll wrapping,
armor wear, heart/selector geometry, item atlas mappings, swing duration,
frame-rate independence, and equip transitions. The loopback test delivers health,
full inventory, slot updates, and server slot selection; it checks the outgoing
selection/swing packets. The ignored GPU HUD test checks visible idle and swing
poses, health-only pixel changes, hotbar stacks, held items, F1 clearing, and
resize. It writes review images beneath the project root's `.local/screenshots`.

```powershell
cargo test --locked --workspace --all-targets
# Uses development textures unless OXIDE_ASSETS points to a Beta installation:
cargo test --locked -p oxide-client hud_and_hand_render_over_world -- --ignored --nocapture
```

## Interaction update

Left click now targets/mines/attacks, right click places/uses/activates. Container screens display server slots/cursor and support transaction synchronization. See [interactions](INTERACTIONS.md). Local diagnostic previews have no survival simulation.

## Rendering corrections

Water uses the Beta still/flow cellular texture animation, metadata corner heights,
a separate alpha-blended pass without depth writes, and camera-sorted triangles.
Leaves use fancy cutout rendering and species sprites/tints. Pig, cow, sheep,
spider, chicken and wolf cuboids use Java dimensions/pivots; cuboid UV orientation
and mirrored limbs are corrected. Walking uses 20 Hz limb phase/amount smoothing
and render interpolation, independent of packet frequency. Spider leg yaw/roll,
head/body separation, three-tick network pose interpolation, wolf sitting/tail
poses, and grounded chicken wings are
handled. Full special attack, death, eating, wet/shake, slime and aquatic animation
parity still requires separate work. Menu title uses the classic stone-block logo
at rest; its original drop-in animation and random splash text are not reproduced.

`menus_inventory_water_leaves_and_string_render` writes review images.
`held_item_material_selector_is_flat` checks that a perspective-held item cannot
sample the icons sheet. `vanilla_chat_drop_crafting_and_armor` verifies
chat, window 0 crafting, armor and Q on the isolated Java server.

## Controls and Oxide Settings

Options > Controls uses Beta's 70x20 key buttons and separate action labels,
including the vanilla binding order, 24-pixel rows and centered Done button.
Custom Toggle flight/Flight speed bindings occupy one extra row. Video Settings
contains Cloud Height, Playermodel FOV, Brightness, Smooth Zoom,
VSync and the saved Renderer selector. The world FOV slider in Options reads `FOV: Quake Pro`
at its maximum of 110 degrees. F3 Watermark in Oxide Settings defaults to ON
and saves as `debug_watermark`. Multiplayer Settings contains Chat Scale, chat
preferences and player appearance controls. OFF hides the (Rust) suffix, preserving FPS,
chunk updates and the rest of F3. The F3 Renderer line shows the active graphics
backend, followed by the CPU model and the GPU Oxide is using. Enable the optional
right-hand panel and Shift+F3 breakdown in Video Settings > Performance. See
[in-game profiling](PERFORMANCE.md#in-game-profiling-f3-panel) and
[reference checks and scope](CONTROLS_AND_OXIDE_SETTINGS.md).

## Multiplayer server details

The multiplayer list uses the same 32/255 dirt tint as the singleplayer list,
with 64/255 dirt bands above/below and four-pixel edge shadows. The lighter
footer starts eight logical pixels above the first button row. Each server has
an expand/collapse arrow; one details panel opens at a time. Expanding reflows
rows and reveals the chosen server without changing selection or joining it.
Only the server description appears in the scrollable panel; the arrow uses
a pixel chevron icon that points up when expanded and down when collapsed.
Hovering player counts still shows the username tooltip. Metadata unavailability
is labelled separately from game-server reachability; unlisted servers remain
joinable. No extra API requests or server status pings were added.

Refresh, Edit, Delete and Cancel share four 72-pixel buttons in the bottom row;
Join Server, Direct Connect and Add Server retain the row above. The collapsed
list still fits five entries at 320x240. Focused UI tests check reflow, revealing
the last expanded row, scroll bounds, footer hit targets, and safe detail clicks.
Offline GPU captures cover collapsed, expanded and scrolled details at two
window sizes in `.local/screenshots/server-details/`.

Validation: 369 workspace tests passed; the final menu suite passed 19 tests.
The offline server-details GPU check passed at both sizes, and its captures were
visually inspected after word wrapping was adjusted. Formatting and strict
Clippy still report existing repository findings (no new Clippy diagnostics).

## Overlays and screens checked against Beta (2026-11-12)

- Vignette (fancy graphics only): `misc/vignette.png` darkens the screen by its
  own brightness times a value easing toward one less the player's brightness.
- A pumpkin worn as a helmet draws `misc/pumpkinblur.png` in first person.
- Starting a record shows "Now playing: C418 - <name>" over the hotbar for 60
  ticks, fading over the last 20 and turning through the hues.
- The durability bar has Beta's dim track under the coloured part.
- Death screen: the title at twice the size and the "Score: &e0" line (Beta
  prints the colour code as text, and nothing in Beta 1.7.3 raises the score).
- Pause menu: "Save and quit to title" in a world of the client's own,
  "Disconnect" on a server, and "Saving level.." pulsing for its first second.
- Options and Controls put Done at `height / 6 + 168`. Controls
  uses 70-wide key buttons with the action written beside each. Escape on these
  screens closes to the game (to the title when opened from it).
- Screens over the world use Beta's gradient (C0101010 to D0101010), including
  the container windows and the sign editor.
- Container windows: the chest is 114 plus 18 per row tall, the dispenser has
  its own title at x 60 and its grid at y 17.
- Connecting, disconnected and Direct Connect use GuiConnecting,
  GuiConnectFailed and GuiMultiplayer's positions and text. Direct Connect keeps
  its own title.

- Title logo: the stone letters are shaded as GuiMainMenu.drawLogo draws them
  (the underside, turned up by the flip, at full brightness; the top at 0.5;
  0.8 and 0.6 on the sides), then added to themselves as its third pass does.
  Each block is centred on its grid place and the black copy sits 0.4 lower
  at 0.98 width. The blocks do not fall in when the menu opens.
- Centred text halves its width as a whole number, as Gui.drawCenteredString
  does, so text of odd width sits a pixel further right than before. The
  splash is anchored at the whole half of the screen width plus 90.

Not done: a map held in the hand is still drawn as a flat icon (maps have no
data or renderer yet). The chat line's cursor does not blink.

## Auto login

Each expanded multiplayer server row includes Auto Login..., opening a masked
password editor scoped to that server endpoint and the launch player name. Save
creates/replaces the password; a blank field keeps an existing password while
updating Auto Login ON/OFF. Delete removes it, and Cancel discards edits.

After the first manual `/login <password>` is sent on an unconfigured multiplayer
connection, Save Password/Not Now asks for consent. Enter alone does not accept
that prompt; Escape declines. Nothing is saved until Save Password is clicked.
In-game chat input and server messages remain uncensored. Passwords are omitted
from chat history and masked only in the settings editor; console logs redact
/login arguments. Saved passwords are never populated back into the editor.
Enabled saved logins are sent once when joining finishes, without waiting for
movement or a server chat prompt. See [auto-login behavior](AUTO_LOGIN.md).
