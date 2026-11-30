# HowManyItems and SinglePlayerCommands

Oxide has two classic Beta 1.7.3 mods built in:

- **HowManyItems** (HMI) 4.2.0: an item list beside every container, item search,
  cheat buttons, and a recipe viewer.
- **SinglePlayerCommands** (SPC) 2.11: chat commands, key bindings, aliases, macros and
  waypoints for singleplayer.

Both are Rust code in Oxide's own modules. No mod code, classes or assets are in the
tree. HMI's behaviour comes from its 4.2.0 source release. SPC shipped without source,
so its behaviour comes from its 2.11 class files, decompiled and deobfuscated. All of
that research stays in the ignored `.local/mods/`. HMI's `icons.png` belongs to the mod,
so Oxide draws its button icons itself (see [Not reproduced](#not-reproduced)).

| Part | Where |
| --- | --- |
| HMI overlay, config file, icons | `ui/item_browser.rs` |
| Recipe viewer and its tabs | `ui/recipe_viewer.rs` |
| HMI in the game (input, drawing, cheats, recipe setup) | `app/items.rs` |
| LWJGL key numbers and names, shared by both mods | `ui/key_names.rs` |
| SPC parser, files, settings and its own commands | `gameplay/commands.rs` |
| SPC commands that act on the world and inventory | `net/network/commands.rs` |
| SPC's world-side helpers and per-tick settings | `simulation/local_world/commands.rs` |
| SPC in the game (chat, key bindings, movement settings) | `app/commands.rs` |
| SPC movement (`setjump`, `setspeed`, `fly`, `longerlegs`, `watermovement`) | `gameplay/player.rs` (`Cheats`) |

## HowManyItems

HMI works in singleplayer and multiplayer.

### Using it

Open any container (inventory, chest, workbench, furnace, dispenser). The overlay fills
the space right of the window:

- **Item list.** Every item and each kind of an item with subtypes, in ID order. Page
  through it with the arrows or the wheel (**Flip Scroll Direction** reverses the wheel).
- **Search.** The box at the bottom matches any part of an item's name, ignoring case.
  Enter focuses it; Delete clears it. **Fast Search** focuses it as soon as you type.
  **Centred Search Bar** moves it to the middle of the bottom edge.
- **Recipe Mode.** Left click an item for its recipes, right click for its uses. R and U do
  the same for the item under the mouse, in the list, a container slot or the viewer.
  Backspace goes back. Show All Recipes (unbound by default) opens every recipe, in a
  container or in the game.
- **Cheat Mode.** Left click gives a full stack and right click gives one. In singleplayer,
  the item goes straight into the inventory. In multiplayer the configured give command is
  sent instead. The day, night, rain and heal buttons work the same way. Dropping a held
  item on the list deletes it (right click deletes one). Clicking Trash with a held item
  deletes it, and with Shift also every stack of it in the window. Shift-clicking Trash
  with nothing held empties the window. Trash appears in singleplayer only.
- **Hide Items Mode.** Click items to hide or show them. Shift-click hides an item's
  higher damage values. Drag to hide a range. Hidden items stay out of the list until
  the mode is on again.
- **O** turns the overlay off and on over a container.

The overlay's gear button opens **HowManyItems - Options**. It is also reachable from
**Oxide Settings > HowManyItems...**. From there:

- **Keybinds...** rebinds the seven keys.
- **Recipe Viewer Settings...** sets the viewer's size and the order of its tabs.
- **Gui Size: Auto/Draggable** chooses a fixed or resizable viewer.

The recipe viewer has a crafting tab and a smelting tab. Each recipe shows its grid and
output, and a **+** that sets the recipe out in the open workbench or inventory grid.
Shift-click **+** to place as many as the inventory holds.

With a texture pack, the recipe backgrounds come from the pack's `gui/crafting.png` and
`gui/furnace.png`, and the buttons from its `gui/gui.png`, as in HMI. The viewer's frame,
tabs and resize corner are HMI's own `icons.png` art, which packs such as PureBDCraft
don't replace, so they keep HMI's grey Beta border. Oxide draws that border pixel for
pixel instead of cutting it from the pack's `container.png`.

Settings live in `config/HowManyItems.cfg` in Oxide's data folder, in HMI's own format,
so an HMI 4.2.0 file can be copied in. Multiplayer commands are `java.text.MessageFormat`
patterns, as in HMI. The give command takes `{0}` username, `{1}` ID, `{2}` count and
`{3}` damage. A command without `{3}` gets a kind of log, wool or dye as `ID:damage`
(`17:1` for spruce), where HMI sent the bare ID and the server gave the first kind; the
server's give command has to accept that form. The defaults are `/give {0} {1} {2}`, `/time set 0` and
`/time set 13000`. Heal and rain are empty, so those buttons stay hidden until they are set.

### Multiplayer

The server stays authoritative:

- Cheat buttons only send the configured chat commands.
- The recipe **+** only makes ordinary window clicks, which the server accepts or rolls back.
- Delete and Trash are singleplayer only, as in HMI.

### Fixes over HMI 4.2.0

- The multiplayer heal command is sent. HMI checked it was not in multiplayer before
  sending it, so it never was.
- Right click with a one-item cursor leaves it empty, not an empty stack.
- Shift-toggling a hidden item checks its bounds, and a drag released off the list
  applies only to the item it started on.
- The recipe **+** leaves armour alone and cannot loop. It never sends clicks for the
  viewer's own slots: HMI sent those as window-0 clicks in multiplayer.
- The viewer's size is saved only when it is draggable.
- Opening HMI's options keeps the container open underneath.
- The toggle key is saved in the config. A missing config value skips only its line,
  where HMI stopped reading the file.

### Kept as HMI does it

- The item list can end with an empty page.
- Going back to an earlier search keeps the page you were on.
- Cheat tooltips show only in singleplayer, but "Delete X" also shows in multiplayer.
- Coal's uses list only its crafting recipes: HMI's smelting tab matches inputs, not fuel.
- Settings are written on every change, though the mode button's tooltip still says
  "Turn off to save config".

## SinglePlayerCommands

SPC runs only in Oxide's native singleplayer worlds, as SPC only ran in singleplayer.
In multiplayer, chat goes to the server unchanged and SPC does nothing.

### Using it

In singleplayer, T or `/` opens chat (Beta opens chat only in multiplayer; SPC added it
to singleplayer). Commands are typed with or without the leading `/`. A leading `@`
runs a command without its output. `help` lists the commands, and `help NAME` explains one.

When a world opens, SPC prints its startup line once per run and runs the `startup`
command if one is set.

Files, as SPC kept them:

| File | Where | What |
| --- | --- | --- |
| `spc.settings` | the world's folder (falls back to `mods/sppcommands/`) | settings and toggles |
| `waypoints.dat` | the world's folder | waypoints (gzipped NBT) |
| `alias.properties` | `mods/sppcommands/` in Oxide's data folder | aliases |
| `bindings.properties` | the same | key bindings, by LWJGL key number |
| `sppcommands.properties` | the same | renamed commands, `COMMAND=NEWNAME` |
| `itemnames.properties` | the same | renamed items, `ID=NAME` |
| `macros/*.txt` | the same | macros, one command per line, `$_1`… for arguments |

The files use SPC's formats, so files from a Java SPC 2.11 install work.

### Commands

These are ported (short names in brackets):

- **Items.** `give`/`item` (`i`), `itemstack`, `dupe`/`duplicate`, `refill`, `repair`,
  `destroy`, `stackcombine`, `superheat`, `helmet`, `itemname`, `search`, `stacklimit`.
- **Moving.** `tele` (`t`), `pos` (`p`), `set` (`s`), `goto`, `rem`, `listwaypoints`
  (`l`), `home`, `return`, `jump`, `ascend`, `descend`, `setspawn`, `platform`.
- **Player.** `kill`, `health`, `heal`, `fly`, `flymode`, `setjump`, `setspeed`,
  `longerlegs`, `damage`, `falldamage`, `firedamage`, `waterdamage`, `watermovement`,
  `keepitems`, `infiniteitems`, `instantkill`.
- **World.** `time` (`get`, `set`, `day`, `night`, `speed`), `timeschedule`, `weather`
  (`rain`, `thunder`, `sun`), `diff`/`difficulty`, `biome`, `explode`, `ext`/`extinguish`,
  `defuse`, `removedrops`, `drops`, `freeze`, `mobdamage`.
- **Mobs.** `spawn` (by name, ID, `random` or `list`), `killnpc`, `killall`.
- **SPC itself.** `help` (`h`), `msg`, `clear`, `output`, `textcolor`, `alias`,
  `ralias`, `rename`, `bind`, `bindid`, `unbind`, `unbindid`, `macro`, `repeat`,
  `startup`, `reset`.

Each command keeps SPC's arguments, limits and messages. Positions show `posY` at the
eyes, as SPC did. Key bindings run when their key is pressed in the game with no screen
open. A bound chat key still runs its command after opening chat, as in SPC.

### Fixes over SPC 2.11

- `timespeed` starts at 0. SPC 2.11 started it at 1, which ran every singleplayer day
  twice as fast.
- `s NAME`, `goto NAME` and `rem NAME` take the whole rest of the line as the name. SPC
  cut the line at a fixed column, which broke the short form `s`.
- `unbind all` works. SPC compared the command word with "all", so it never ran.
- `bind list` with no bindings says so. SPC threw an exception.
- Removing the last waypoint is saved. SPC wrote nothing, so the waypoint came back.
- `alias` with no arguments, `repeat` with no last command and `helmet` with no item
  give errors instead of exceptions.
- `give sign`, `bed`, `cake`, `wooden door` and `iron door` give the item. SPC took the
  first ID with the name, which is the placed block and has no proper inventory icon.
- A macro that runs itself stops after 16 levels, where SPC overflowed the stack.
- `timeschedule` from 20:00 to 20:15 stays on the same day. SPC compared the end
  minute with the start hour, so it skipped a day whenever that minute was smaller.

### Kept as SPC does it

- Positions print `posZ` one higher than it is.
- `killnpc` kills without loot, and `killall` counts mobs already dying.
- `spawn` places mobs at eye height with no spawn setup: sheep are white and spiders
  have no jockeys.
- `itemstack ITEM` with no quantity gives a full stack of full stacks.
- `rename` lasts until the world closes. `sppcommands.properties` is the permanent way.
- A time schedule set but not yet triggered is not reloaded with the world, because SPC
  loads it only after it has moved the clock once.
- Fly hovers and climbs or dives with the view, at the jump speed for Space and Shift.
  `kill` does nothing with `damage` off.

### Deviations

- Stacks are capped at 127, which is what a save's signed count byte keeps.
- `spawn list` lists entities by ID. SPC used Java's `HashMap` order, which changes
  between JVMs.
- `Giant` and `Monster` can't be spawned: Oxide has no model or AI for them. `killall`
  still accepts their names.
- `help` lists only the ported commands, and leaves out the tab Beta's font can't draw.
- The `.properties` files are written without Java's date comment.

### Not reproduced

| Command or feature | Why | Alternative |
| --- | --- | --- |
| `sc`, `plugin`, `phelp`, WorldEdit (`spc_WorldEdit`) | They run JavaScript or load Java plugin and WorldEdit jars at runtime | Macros cover command scripts |
| `update` | It checked a long-gone web page for new SPC versions | Oxide's own updates |
| `skin`, `reskin` | They fetched skins from services that are gone | Oxide's player appearance settings |
| `world` (load, new, backup, exit), `resize`, `config`, `music`, `achievement` | They drove Beta's menus, window and sound engine from chat | The Singleplayer menu, window controls and Options |
| `useportal`, `spawnportal`, `ride`, `clone`, `cyclepainting`, `bring`, `cannon`, `exterminate`, `confuse`, `confusesuicide`, `spawnstack`, `spawncontrol`, `chest`, `dropstore`, `grow`, `instantplant` | Each needs world behaviour Oxide's simulation doesn't expose to commands yet (portal travel on demand, mounting, entity copying, block growth, chest storage outside the world) | `spawn`, `tele`, `give` and the normal game |
| `slippery`, `flammable`, `maxstack`, `clearwater`, `light`, `atlantis`, `itemdamage` | SPC changed Beta's global block and item tables by reflection, which changes every world and rule using them | None yet; they would need per-world overrides in the registry |
| `freecam`, `freezecam`, `moveplayer`, `noclip`, `reach`, `instantmine`, `superpunch` | They replace the camera, collision, targeting or mining code in many places | Hydra flight and the existing camera modes |
| `invisible` | Undocumented in SPC: it toggled a flag that nothing in SPC read | None needed |
| Lightning from `weather` | Bolts are made only inside the weather tick | `weather thunder` |
| The ghast part of `mobdamage` | Ghasts shoot from their own timer, which the setting can't hold | `freeze` stops ghasts too |
| `macro create`, `edit`, `folder` | They opened the desktop's text editor or file manager | Edit the files in `mods/sppcommands/macros/` |

## Tests

- `gameplay::commands::tests`: properties files, Java number formats, item parsing,
  aliases, renames, help, key bindings, output colours, toggles, fly, waypoints, the time
  schedule and stacking.
- `net::network::tests::spc_runs_in_singleplayer`: the
  commands typed into a real singleplayer session.
- `local_world::tests::spc_settings_change_world`: damage, falls,
  fire, time speed, infinite items, drops, frozen mobs, instant kill, killnpc, killall,
  keepitems through death and respawn, home, setspawn, platform and extinguish.
- `player::tests::spc_changes_movement`: jump height,
  speed, step height, fly and water.
- HMI: the `item_browser`, `recipe_viewer` and `app::items` tests, the GUI screen tests,
  `hmi_cheats_change_world`, and the GPU captures in
  `renderer::tests` (overlay, viewer with both tabs, and settings screens), saved under
  `.local/screenshots/hmi`. `item_browser_screens_render_in_purebdcraft` takes the same
  captures with the user-owned PureBDCraft pack (or `OXIDE_TEST_TEXTURE_PACK`) into
  `.local/screenshots/hmi-purebdcraft`, and reports a skip without it.
