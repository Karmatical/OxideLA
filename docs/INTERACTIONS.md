# Interactions

## Ownership

Oxide is a protocol 14 client, independent of server implementation. The server
owns block placement, neighboring updates, loot rolls, tool wear/breakage,
entity health, inventory changes, sleep eligibility, and container contents.
Oxide computes targets, local mining progress, placement preflight, animation,
and feedback, then sends the ordinary Beta packets. There are no custom
interaction packets and no client-side creation of multiplayer drops.

Oxide predicts placement and completed breaks locally, then reconciles terrain
with server updates. A slab placed on a slab of the same kind is predicted as the
double slab it joins into. Inventory consumption remains server authoritative.
Container click results commit after server acceptance.
Teleports clear the action and feedback. Target
changes, focus loss, Escape, and release cancel active mining. Changing the held
item does not: as in both of Beta's controllers, the break carries on at the new
tool's speed. Nor does a server update to the targeted block: Beta tracks mining by
position, so doors, trapdoors, levers and buttons toggled by the first left click
(and redstone ore lit by it) keep their break progress instead of being clicked
again every tick. Unconfirmed
break attempts time out instead of repeating a completion every frame.

## Picking and mining

Survival block reach is 4 blocks, entity reach is 3, measured from the camera's
eye. The nearest selectable block occludes entities. Selection uses the Beta
metadata bounds, including slabs, snow, doors, trapdoors, ladders, plants,
buttons/levers and signs. Stairs select as a full cube, as in Beta, while physical
collision uses two boxes. Entities have their own dimensions and collision
border; dropped items and projectiles are not attack targets.

A fixed 20 Hz controller sends digging packet 14 with start (0), cancel (1), or
finish (2). Initial clicks establish a target without a progress tick; instant
blocks complete on start. Continuous mining accumulates Java float strength and
adds a five-tick completion delay. Switching targets starts fresh. Ten
crack tiles (240–249) and a depth-tested outline use independent dynamic buffers.
The outline matches Beta's 2-pixel GL lines at 40% black: each edge is widened
in screen space, so it keeps that width at any distance.
Hand animation rate is independent of block damage.

The runtime data comes from executing a SHA-1 checked vanilla Beta client:
block hardness, harvest-by-hand material flags, each tool's speed/harvest matrix,
and maximum damage. Strength is `speed / hardness / 30` for harvestable blocks,
and `1 / hardness / 100` otherwise. Water and airborne penalties each divide
speed by five, **only on the harvestable path**. Negative hardness never
progresses; zero hardness is instant. These details matter: a diamond pickaxe
has speed 1 against obsidian in Beta, and shears have speed 5 against wool.

Server slot updates supply actual wear and stack breakage. Item entities and
pickup/slot packets supply drops. The client neither substitutes modern loot
rules nor assumes that server plugins accept the action.

## Placement and activation

Packet 15 contains the clicked block, protocol face (bottom/top/north/south/
west/east), and full held stack including damage. The server derives placement
facing from the player's protocol pose. Air use uses coordinates -1 and face 255.
Packet 7 attacks or interacts with the picked entity. As in `Minecraft.runTick`,
every right-click press uses at once, even a tap released before the next tick,
and restarts the held repeat, which then fires every 5 ticks. The post-mining
delay only holds back further mining, never right-click.

Placement preflight covers occupied destinations, world height, loaded terrain,
player collision (checked at the feet sent to the server, not the interpolated
camera), other mobs/players/vehicles/falling blocks/primed TNT, directional blocks, mounted blocks, flora/soil, cactus side
clearance, cane water support, chest adjacency, and two-block beds/doors. The
packet retains the original hit; it never sends the destination as the clicked
block. Plant light checks and final world conditions remain server-side.
Bed/door metadata proposals account for both halves; server metadata is the
rendered truth. The preflight is conservative at unloaded chunk edges.

Activation takes priority over placing a held block: wooden doors, iron doors
(server/power controlled), trapdoors, buttons, levers, beds, chests, workbenches,
furnaces, dispensers, repeaters, cake and jukeboxes all receive ordinary use
packets. Sleep notifications disable interactions/physics until waking; Escape
sends the vanilla leave-bed entity action. The sleeping camera pose is pending.

Container packets 100/101/103–106 manage the active window, slots, cursor,
progress, and transactions. Only one click transaction is in flight at a time.
Clicks send the expected vanilla return stack and wait for acceptance before committing their computed slot/cursor changes, because vanilla suppresses redundant slot updates for accepted clicks. Explicit server updates take precedence when they arrive. Rejections discard the computed result, receive the required transaction acknowledgement, and retain server resynchronization. Chest/workbench/furnace/dispenser and personal window 0 use vanilla panels and
slot coordinates. A chest window has `size / 9` whole rows, as `ContainerChest`
does, so a 40-slot `InventoryPlayer` (Essentials' disposal and free signs) opens
with four rows and the player's slots right after them. Personal inventory has four crafting inputs and four armor
slots; workbenches have nine crafting inputs. The exported 151 recipes support
shaped offsets, mirroring, wildcard damage and shapeless ingredients. Taking a
craft result consumes ingredients, including milk-bucket containers. Specialized
furnace Shift transfers, drag distribution and tooltips remain incomplete.

## Feedback

Using flint and steel plays Beta's positional ignition sound at the center of
the empty space next to the clicked face. Multiplayer plays this as immediate
local feedback and the server resolves the fire placement and tool wear.

Hit debris and periodic mining sound accompany progress. Accepted block changes
produce break/placement feedback; rejected identical block updates do not.
Debris is bounded at 1024 particles, sound files are local Ogg resources, and
missing audio output is nonfatal. Legacy door/click/fizz and block-break server
effects are recognized. These are baseline effects: full particle collision,
stereo spatial mixing and all server effect variants remain incomplete.

## Checks

CPU tests exercise reach/shape rays, mining timing independent of render rate,
material/tool edges, placement support/collision, packet bytes/alignment,
container ownership/rejection, and existing movement/meshing behavior. GPU
checks cover feedback draw/clear and container rendering, plus existing atlas,
HUD, entity, and chunk-stream rendering.

For the disposable Java server started by `scripts/start-test-server.sh`:

```bash
OXIDE_TEST_SERVER=127.0.0.1:25566 cargo test --locked -p oxide-client vanilla_interaction_roundtrip -- --ignored --nocapture
```

When `LIVE READY` appears, use its server console:

```text
give Oxide_Parity 278 1
give Oxide_Parity 1 64
give Oxide_Parity 54 2
```

The fixture walks to collect the given items, places and mines a stone block,
checks a premature mining completion, observes server durability/cobblestone,
opens a chest, moves a stack using cursor transactions, and closes the window.
It modifies only the explicitly selected disposable test world. Repeated runs
leave fixture blocks/items there; use a new test directory for a clean world.

## Native menus and item dropping

The default launch opens the title screen. Multiplayer edits the server address
and username, connects on a worker thread, and reports cancellation/failure in
screen. Pause leaves multiplayer networking active. E opens player window 0;
Escape/E closes it. Closing waits for an outstanding click acknowledgement.
Q sends digging status 4 at zero coordinates/face, dropping one selected item;
incoming server inventory updates determine the count. T and / open the chat
input; packet 3 carries at most 100 UTF-16 code units. The log retains 100 server
messages, wraps color-coded text, fades closed chat, and supports open scrolling.

The isolated vanilla fixture can run without manual `/give` console steps (the
launcher already ops `Oxide_Parity`):

```bash
cargo test --locked -p oxide-client vanilla_chat_drop_crafting_and_armor -- --ignored --nocapture
```

The fixture was run successfully against the same supplied vanilla Java server
as the stone/chest fixture. This verifies that sequence, not every recipe.
