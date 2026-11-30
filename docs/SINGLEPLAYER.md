# Native singleplayer

Singleplayer runs the Beta world inside Oxide, the way Beta 1.7.3's own
singleplayer does: there is no server and no packets. `local_world` is the
world, and the game thread ticks it (`Minecraft.runTick`). While a world is
open, the session's terrain and inventory are the world's own, so mining,
placing and inventory clicks change the world directly
(`PlayerControllerSP`). Multiplayer is unchanged and stays server-authoritative.

A vanilla server JAR is still used instead when one is configured
(`--singleplayer-server`, `OXIDE_BETA_SERVER`, or `singleplayer-server.txt` in
the settings folder). It keeps its player in `players/`, which the native world
does not read.

## Stages

1. **Done:** the world in the game. Beta saves (`level.dat` with the player,
   McRegion chunks, `session.lock`), terrain generation and decoration from
   the seed, Beta's lighting queue, chunk loading around the player, block
   ticks (fluids, sand and gravel, blocks losing support, growth, leaf decay,
   fire, snow and ice), weather and lightning, mining, placing, signs,
   inventory and crafting, and day time.
2. **Done:** item drops, throwing and pickup, falling sand and gravel, the
   player's health, damage, death and respawn, chests, furnaces, dispensers,
   workbenches, note blocks and cake.
3. **Done:** mobs. Pigs, sheep, cows, chickens, wolves, squid, zombies,
   skeletons, spiders, creepers and slimes, and riding.
4. **Done:** the Nether: its terrain, portals and travel, ghasts, fireballs and
   zombie pigmen.
5. **Done:** boats, paintings, rails, minecarts and fishing.

## Saves

A world folder holds `oxide-world.json` (name and seed text) and the Beta level
in `world/`. Worlds saved before the rename to Oxide keep `hydra-world.json`,
which still loads and is updated in place. The level is a normal Beta 1.7.3 singleplayer save:

- `level.dat` holds the world info and the player under `Data.Player`, with
  `Pos` at eye height, as `EntityPlayerSP` writes it (0.2 up while asleep). A
  player saved asleep gets up beside the bed on loading, and a fall, the
  breath left and the speed carry over (`FallDistance`, `Air`, `Motion`,
  `OnGround`).
- Chunks are McRegion NBT. Items, falling blocks, lit TNT, arrows, snowballs,
  boats, minecarts, paintings, pigs, sheep, cows, chickens, wolves, squid,
  zombies, skeletons, spiders, creepers, slimes, ghasts, zombie pigmen,
  chests, furnaces, dispensers, note blocks, jukeboxes and moving piston
  blocks load and save with their chunk; other entities and tile entities
  (other mobs, spawners) are kept and written back unchanged.
- `session.lock` is written on open and checked before each save.
- The Nether's chunks go in `DIM-1/region`, and the player's `Dimension` (0 or
  -1) picks the world that opens, as in Beta. Nether chunks keep an all-zero
  `HeightMap`, as `ChunkProviderHell` leaves it, so plants there count as
  under the sky.

Autosave and outgoing chunk writes use immutable chunk snapshots and a bounded
I/O queue. Saved chunks are read ahead through the same worker, so a returning
player sees the latest queued write before a chunk reloads. A save
acknowledgement leaves later edits eligible for the next save. Routine streaming
keeps the nearest-first load list until the player crosses a chunk boundary or
the effective view distance changes. Video Settings > Performance > Local
Chunks can tighten the retention window and save and unload distant chunks as
the stream catches up. The minimum simulation window stays active. The region cache holds up to 32 open files
and 128 missing-region entries, and flushes dirty files before eviction.

World exit and dimension changes wait for a full save and region flush.
Chunk installation, population, simulation and lighting run on the game thread.
Lighting recomputation keeps the affected columns in fixed-size stack storage
and skips the column-height lookup for block-light updates.
[Release measurements](PERFORMANCE.md#november-2026-release-audit).
The portal loading screen installs its chunks in traversal order. Portal
arrival looks at indexed blocks in loaded chunks and keeps the original
nearest-portal tie order.

## Java Beta world imports

Open Singleplayer and click **Import...**. Choose the Java Beta 1.7.3 world
folder containing level.dat (not the entire saves directory) in the folder picker.
The importer copies the world into Oxide's saves and selects it in the list;
play it with Play Selected World. Close Java before copying so the source is
consistent. The original world stays untouched, and duplicate names create
separate copies. The picker and copying run in the background, and incomplete
imports are not listed as playable worlds. Windows uses its built-in folder
picker; Linux needs zenity or kdialog, and macOS uses its system folder picker.
Symbolic links/reparse points are rejected rather than followed.

Alternatively launch with `--import-world "path/to/WorldFolder"`. Standard Java
world folders copied manually into Oxide's saves also appear without needing an
oxide-world.json file. Windows saves are under `%LOCALAPPDATA%/OxideClient/saves`
(APPDATA fallback); other platforms use the project's `.local/saves`.

Supported worlds use McRegion version 19132, as Beta 1.7.3 does. Player data,
region files, the Nether and unknown NBT/files are copied; session.lock is not.
The native save reader checks the copied level.dat and falls back to level.dat_old.
Modern Anvil saves cannot be used. Alpha saves need conversion by opening once
in Java Beta 1.7.3 first. This is save-format support, not a promise that Oxide
simulates every Java behavior identically. The optional configured Java server
still uses its own players/ files rather than the singleplayer Data.Player.

Import/discovery regression fixtures verify source preservation, duplicate imports,
player/seed/chunk reading, Nether files, backup metadata, rename/delete and modern
format rejection. The workspace passed 405 tests (79 ignored); renderer checks
passed 55 with the previously confirmed entity camera-origin assertion still
failing. Existing repository formatting/Clippy failures remain. The world-menu
Import button and spacing were visually checked in the renderer capture.

## How the world runs

- **Opening** (`Minecraft.startWorld`, `changeWorld`): a new level finds its
  spawn by Beta's random walk to sand. "Building terrain" then loads the chunk
  under every 16th block within 128 of the player, draining the light after
  each. A new player starts one block above the spawn, rises until clear
  (`preparePlayerToSpawn`) and faces north (`flipPlayer`). A new world is
  saved at once.
- **Chunks** (`ChunkProviderLoadOrGenerate`): only chunks within 15 of the
  player's chunk exist; the player's chunk uses the truncated position, as
  Beta does. Each frame Oxide loads the nearest missing chunks within the
  renderer's reach (16, 8, 4 or 2 chunks by render distance, never fewer than
  the 9 that random ticks touch), for up to 8 ms. Saved chunks are read on the
  game thread; new ones are generated ahead on a worker thread (up to 16 at a
  time, the same chunk the game thread would make), and the loading screens
  wait a frame for one still being made. Populating and lighting stay on the
  game thread. A chunk populates once its
  +X, +Z and +XZ neighbours exist. Chunks leaving the window are saved if
  modified and dropped.
- **The Nether** (`ChunkProviderHell`, `WorldProviderHell`): netherrack over a
  lava sea below 32, soul sand and gravel near 64, a bedrock floor and roof and
  wide, flat caves, then lava springs, fire, glowstone and mushrooms. Its
  decoration goes on from wherever the last generated chunk left the
  generator's random, as Beta's does. There is no sky light, weather or day,
  lava runs as far as water, water from a bucket boils away and a bed blows up
  (a flaming explosion of 5, one block past its head, as Beta places it).
- **Portals** (`BlockPortal`, `Teleporter`, `Minecraft.usePortal`): fire on
  the floor of an empty obsidian frame two wide and three high fills it with
  portal, which goes out when the frame breaks. Four seconds in a portal take
  the player to the other dimension (the trigger and travel sounds unplaced,
  as `playSoundFX` plays them), an eighth or eight times as far from the
  middle: the old world is saved and left, the terrain around the player is
  built behind Beta's "Entering the Nether" (or "Leaving the Nether") screen
  with its "Building terrain" bar, the world waiting meanwhile, and the player comes out of the nearest portal within 128 blocks (nearest to a point 3.24 above the eyes, where `usePortal` leaves `posY`), or
  a new one built at the nearest ground with room (on an obsidian ledge
  between heights 70 and 118 if there's none). The portal the player arrives
  in doesn't send it back until it steps out. Dying in the Nether respawns in
  the Overworld, after a "Leaving the Nether" screen builds the terrain where
  the player would have come out, as `Minecraft.usePortal` does.
- **Ticks** (`Minecraft.timer`): 20 a second and up to 10 per update. After a
  stall, the client keeps up to 500 ms of pending deadlines and yields after an
  update batch spends 4 ms on ticks. A tick completes before yielding, and
  remaining due ticks run in order on later updates. Every screen pauses but
  the containers and the death screen, so the
  sign editor pauses too, as in Beta. The chat key does nothing in
  singleplayer (`Minecraft.runTick` opens chat only in multiplayer). Each tick runs
  `World.updateEntities` (items, falling blocks, the player's damage and
  pickup, furnaces), then `World.tick`: weather, sky darkness, time, an
  autosave every 40 ticks, scheduled block ticks and random ticks within 9
  chunks. Cave sounds share the random ticks' picks: once the counter (6000 to
  17999 ticks after the last) runs out, a dark air block without sky light 2
  to 8 blocks from the player sounds.
  Lightning sets fire only on Normal and Hard, and the difficulty follows the
  options live. A bolt (`EntityLightningBolt`) then flashes up to three more
  times, a random 0 to 9 ticks apart, setting fire where it struck at any
  difficulty, and while lit strikes everything within 3 blocks and up to 9
  above: 5 damage as fire and set burning; a pig becomes a zombie pigman and a
  creeper is powered. The session's bolt replays the world's random, so its
  flashes match.
  Under Fancy graphics snow neither falls on leaves nor stays there once a
  neighbour changes (`BlockSnow.canPlaceBlockAt` asks the leaves, which are an
  opaque cube only under Fast).
- **Light** (`World.updatingLighting`): up to 499 queued boxes each frame.
- **Saving** (`World.saveWorld`): the level and player, then at most two
  chunks per autosave: modified ones first, then chunks entities stand in or
  left, each at most once in 600 ticks (`Chunk.needsSaving`); everything when
  leaving the world. A failed autosave is printed and play goes on, and a
  world stopped by any other error is saved before its error screen. A level
  whose `level.dat` is missing opens from `level.dat_old`.

## The player

- **Mining** (`PlayerControllerSP`): a press clicks the block: it puts out
  fire on the clicked face, runs `onBlockClicked` (note blocks play, cake is
  eaten, redstone ore glows, doors, trapdoors, levers and buttons work, flint
  and steel marks TNT lit), and breaks a block that gives way at once, counting
  water and leaving the ground as Beta does. Holding the button then adds damage
  each tick; moving to another block restarts the damage without a click, and
  after a break there are 5 ticks' wait. Whether the held tool can harvest is
  decided before it wears (2 for swords, 1 for tools, 1 for shears on leaves and
  cobweb). Unlit TNT drops itself; ice over a solid or liquid block leaves
  water.
- **Placing** (`sendPlaceBlock`): a block that activates takes the click:
  doors, trapdoors, levers, buttons and repeaters, the containers, note blocks
  (next pitch, then play) and cake (heal 3 when hurt). Otherwise the held block
  is placed by `placement::plan` and one is used. Starting to dig plays a note
  block, eats cake and lights redstone ore.
- **Items** (`EntityItem`): mined blocks drop as items, picked up from a block
  around the player once their delay is over, with the pop and the item flying
  to the player. Q throws one of the held stack; clicking outside a window
  throws the cursor; closing the inventory or workbench throws its grid and the
  cursor. Items burn, take lava, and vanish after 5 minutes. As an Oxide addition
  that Beta lacks (later releases' merging), every 25 ticks and on entering
  another block an item joins the items of its kind whose boxes touch its own
  widened by half a block, while together they fit in one stack: the smaller goes
  into the larger, keeping the longer pickup delay and the younger age. Items,
  falling
  blocks and lit TNT land on boats (in multiplayer too, for the items and
  falling blocks the client moves between server updates).
- **Falling blocks** (`EntityFallingSand`): sand and gravel fall as entities
  and land as blocks, or drop as an item where they can't.
- **TNT** (`EntityTNTPrimed`, `Explosion`): TNT clicked with flint and steel, or
  caught by fire, is lit; it hops, bounces and explodes after 80 ticks. The
  explosion's rays are worn down by each block's resistance (from
  `data/beta-reference.json`); the blocks they reach drop items three times in
  ten and TNT among them is lit with a 10 to 29 tick fuse. Items, falling
  blocks, TNT and the player within twice the size are hurt and pushed by how
  near and how exposed they are. The blocks go in Java 8's `HashSet` order.
- **Redstone** (`BlockRedstoneWire`, `BlockRedstoneTorch`,
  `BlockRedstoneRepeater`, `BlockPressurePlate`): levers, buttons, plates and
  torches give power, strong into the block they sit on or hang from and weak
  around them; a normal cube passes strong power on. Wire takes 15 from power
  or one less than the wire beside, up and down steps included, and notifies
  around what turned on or off in its static `HashSet`'s order. Torches go out
  two ticks after their block is powered and burn out after eight changes in
  100 ticks. Repeaters wait 1 to 4 redstone ticks and stay on at least that
  long. Stone plates feel living things and the player, wood plates anything
  that moves through `moveEntity` (not arrows); they're checked again every 20
  ticks. Powered wire gives off red dust as bright as its power, and lit
  repeaters at their torches. Wire doesn't power wire through a block (a
  note block included); a torch or repeater does. Power opens doors and
  trapdoors, lights TNT and plays note blocks. As
  in Beta, a repeater alone doesn't work a door, TNT or note block, as they
  only listen to blocks that `canProvidePower`.
- **Dispensers and pistons** (`BlockDispenser`, `BlockPistonBase`,
  `TileEntityPiston`): power at a dispenser or above it fires it four ticks
  later: a random stack gives one item, an arrow, egg or snowball flies out of
  the front and anything else falls out; empty, it clicks. A powered piston pushes up to 12
  blocks, breaking what can't move (doors, plants, wire); obsidian, bedrock,
  containers and extended pistons stop it. The moving blocks go half a block a
  tick, carry what is in their way (mobs and the player stepping up half a
  block, as in their own moves), collide where the last tick left them, and
  land a tick after they arrive. A sticky
  piston pulls back the block in front. A piston is placed facing down before
  it turns to the player, so a powered one can push down first, as in Beta.
  A furnace or dispenser first faces away from a lone opaque neighbour
  (`setDefaultDirection`), then turns to the player, each with its
  neighbour updates.
- **Health** (`EntityLiving`, `EntityPlayer`): falls past 3 blocks, drowning,
  fire, lava, cactus, suffocation and the void hurt, with half a second of
  invulnerability after a fresh hit. Armour takes its share in 25ths and wears.
  Peaceful heals half a heart a second. Death flings everything carried, and
  the body (a 0.2 block box, `EntityPlayer.onDeath`) hops 0.1 up and away from
  its killer, then falls and slides without input until the respawn; the
  respawn walks the spawn to solid ground and builds the terrain there a
  little each frame behind the "Respawning" screen.
- **Beds** (`BlockBed`, `EntityPlayer.sleepInBedAt`, `wakeUpPlayer`): a bed
  takes a player at night from within 3 blocks across and 2 up, and marks
  itself occupied. The player is laid on it with its eyes 0.2 above the
  mattress in a 0.2 block box, as mobs, pickups, hits and explosions find it,
  and the screen darkens over 100 ticks
  (`GuiIngame`'s sleep fade; in multiplayer too, then lightening for 10 ticks
  after the wake packet). Once every player has slept 100 ticks, time jumps to the
  next morning, the rain stops and the player stands up on the first free
  place round the bed, which becomes the spawn. Breaking the bed or a hit wakes
  the player without setting it. Respawning goes beside the bed, or says it
  was missing or obstructed and uses the world spawn. There is no bed screen,
  as in Beta singleplayer.
- **Containers**: the window shows the tile entity's own slots, so clicks
  change it at once; a large chest joins its neighbour. Furnaces smelt every
  tick and swap between lit and unlit without losing their contents. Broken
  containers scatter what they held. The window closes when its block is gone
  or more than 8 blocks away, or the player stands in a portal (in multiplayer
  too). Chat and the other screens stay open.
- **Animals** (`EntityLiving`, `EntityCreature`, `EntityAnimal`): pigs,
  sheep, cows and chickens spawn as `SpawnerAnimals` places them (17 by 17
  chunks around the player, at most 15 per 256 chunks, on grass in light above
  8, 24 blocks from the player and the spawn point; sheep get their fleece
  colour), and despawn far from the player. They walk with Beta's living
  physics (half-block steps, ladders, water and lava, webs and soul sand), now
  and then stroll toward grass along a `Pathfinder` path, watch a player who
  comes near, burn, drown, fall, trample farmland and push each other and the
  player apart. Hits use the held item's damage (one more while falling or
  standing), knock back, give half a second of invulnerability, and wear swords
  and tools. Dead animals drop pork (cooked when burning), leather, feathers or
  their wool. Chickens lay eggs and flutter down; shears take 2 to 4 wool off
  a sheep, dye recolours it, a saddle goes on a pig and an empty bucket milks a
  cow. Every entity is drawn between the world's last two ticks, with the legs,
  turn, hurt and death times the world gave it; a frame drawn after the next
  tick is due but before it has run holds the last pose, and a corpse goes
  with its death burst when the world drops it.
- **Riding** (`Entity.mountEntity`, `updateRidden`): using a saddled pig gets
  on, and using it again gets off on top of it. The pig wanders as it likes
  with the rider on its back, and the rider waits for its mount's update each
  tick. A fall hurts the rider as much as the mount, and a pig falling more
  than five blocks with the player on it is "When Pigs Fly". One spider in a
  hundred spawns with a skeleton on its back; the skeleton gets off when the
  spider dies. Riding isn't saved, as in Beta.
- **Boats** (`EntityBoat`, `ItemBoat`): a boat goes on top of the block the
  player looks at within five blocks, still water included. It floats by how
  much of it is in water, the rider steers it, and it turns toward where it
  goes. It's solid to the player and to mobs, and it stops against every
  entity's box. Hits rock it; past 40 damage (five bare-handed hits) it breaks
  into three planks and two sticks, and so does running into something at more
  than 0.15 blocks a tick sideways. A head-on hit only stops it, because Beta
  zeroes the blocked speed before checking. Its rider falls with it, and a
  portal takes the player off.
- **Rails** (`BlockRail`, `RailLogic`, `BlockDetectorRail`): a rail turns to
  join the rails next to it, bending at corners and sloping up to a rail a
  block higher, and the rails it joins turn to meet it. Where three meet, a
  change of power next to the plain rail flips its bend. A powered rail is on
  while it's powered or joins, along a straight line, a powered rail that is
  (up to eight away). A detector rail gives power while a minecart is on it
  and checks again every 20 ticks.
- **Minecarts** (`EntityMinecart`, `ItemMinecart`): a minecart, chest cart or
  furnace cart goes in the middle of the rail it's used on. On rails it keeps
  to the track, speeds up downhill and loses speed going up, slows by 4% a
  tick (less with a rider), is braked by an unpowered powered rail and pushed
  on by a powered one, or off a wall from a standstill. Off rails it slides
  and falls. It stops against every entity's box but isn't solid itself, as
  in Beta. The player and mobs push carts, and a mob walking into a plain
  cart moving faster than 0.1 gets in. Using a plain cart gets on or off, a
  chest cart opens its 27 slots, and a furnace cart takes coal (1200 ticks of
  fuel) and is pushed away from the player. Carts bump each other, with
  Beta's odd check that lets most pass unless lined up east to west. Five
  bare-handed hits break one into a minecart and its chest or furnace, the
  chest spilling what it held. Saved with its type, fuel and push, and its
  chest's items.
- **Fishing** (`EntityFish`, `ItemFishingRod`): the rod casts a hook from the
  player's eyes. It floats in water, and a fish bites one tick in 500 (300
  under open rain), pulling the hook under for 10 to 39 ticks. Reeling in
  during a bite throws a raw fish at the player and wears the rod by 1; a
  hook caught on an entity (any mob, boat, cart, or a painting, which falls)
  pulls it in and wears 3; one stuck in a block costs 2 and stays a minute
  if left. The hook goes when the rod leaves the player's hand or it's more
  than 32 blocks away. It's drawn with its line from the player's hand, the
  held rod shows its cast icon (a stick in third person), and catches count
  toward Fish caught. Hooks aren't saved, as in Beta; in multiplayer Beta
  draws no line.
- **Paintings** (`EntityPainting`, `ItemPainting`): used on the side of a
  block, a painting picks at random from the art that fits there: nothing
  solid in front, solid blocks behind it all, and no other painting in the
  way. Every 100 ticks it checks again and falls off as an item if it no
  longer fits. Any hit, an arrow, an explosion or lightning takes it down.
  Saved with its art, facing and block, as Beta saves it.
- **Monsters** (`EntityMob`, `EntityCreature`): zombies, skeletons, spiders
  and creepers spawn first in the same pass (at most 70 per 256 chunks, none
  in Peaceful), where the sky light and the light pass their rolls and it's
  darker than half; a storm counts as night. They go after the player within
  16 blocks in sight (spiders only in the dark, seen or not) or whoever hit
  them, path toward it, sidestep while fighting, and age faster in the light.
  Zombies hit for 5 and spiders for 2 within 2 blocks every 20 ticks, scaled
  by the difficulty (a third plus one in Easy, half again in Hard), with
  knockback; spiders leap and climb walls; skeletons fire an arrow every 30
  ticks within 10 blocks; creepers swell within 3 blocks and explode after 30
  ticks (size 3, 6 when powered). Zombies and skeletons burn in the sun.
  Drops: feathers, string, gunpowder, arrows and bones; a creeper killed by a
  skeleton's arrow drops a record. Peaceful sends them away. A sleeper may be
  woken by one that could walk to the bed (`performSleepSpawning`), instead of
  the night being skipped.
- **Wolves** (`EntityWolf`): two in 42 of the animal rolls in forest and
  taiga, up to 8 a chunk. A bone tames a wild wolf one time in three: it sits,
  heals to 20 and takes the player as its owner. The owner's click makes it sit
  or stand, and raw or cooked pork heals a hurt one. A tame wolf follows its
  owner from more than 5 blocks (appearing beside them past 12 when there's no
  path), sits when its owner isn't there, and goes for what its owner hits or
  whatever hurts its owner (not creepers). Hit by the player, a wild wolf turns
  angry and so do the wild ones within 16; wild wolves now and then hunt a
  sheep. Bites do 2, or 4 from a tame wolf; other mobs' hits on a wolf count
  half. Wet wolves shake off once dry. Tame wolves don't despawn; wolves drop
  nothing.
- **Slimes** (`EntitySlime`): 1, 2 or 4 across, spawned with the monsters
  below y 16 in one chunk in ten (the seed's slime chunks), the smallest even
  in Peaceful. They face a player within 16 blocks and hop at them every 10 to
  29 ticks (three times as often when near), squash on landing, and hurt a
  player they touch and see by their size (no difficulty scaling). One killed
  at exactly no health splits into four of half the size; the smallest drop
  slimeballs.
- **Squid** (`EntitySquid`): up to 5 per 256 chunks spawn in water. They
  breathe under water, swim in strokes along a heading they change now and
  then, flop and fall out of water, and drop one to three ink sacs.
- **Ghasts** (`EntityGhast`, `EntityFlying`): with zombie pigmen, the only
  things the Nether spawns, one try in twenty and at most one a chunk, not in
  Peaceful. They fly without gravity toward a point up to 16 blocks off while
  the way there is clear, face a player within 64 blocks and, seeing them,
  charge for a second (their mouth glows for the second half) and spit a
  fireball, then wait two more. They don't burn and take no fall damage, and
  drop gunpowder.
- **Fireballs** (`EntityFireball`): pushed on along the ghast's aim, shaken a
  little, by a tenth of a block a tick per tick, and slowed by 0.95 (0.8 in
  water). The first block or entity in the way (the ghast only after 25 ticks)
  is hit for nothing and the fireball bursts in a flaming explosion of 1.
  Hitting one, by hand or with an arrow or snowball, sends it where the hitter
  looks. They aren't saved.
- **Zombie pigmen** (`EntityPigZombie`): fire-immune zombies with a gold
  sword's look that stroll at a zombie's pace and leave the player alone until hit. Hit by the player, it
  and every zombie pigman within 32 blocks turn angry for 20 to 40 seconds
  (saved as `Anger`), grunt, and chase at almost twice the speed, hitting for
  5 at Normal. They drop cooked porkchops.
- **Arrows** (`EntityArrow`, `ItemBow`): the bow takes an arrow from the
  inventory and fires it where the player looks. Arrows fall and drag, stop at
  the first block with a collision box or the nearest entity in their way, and
  hurt by 4 (blamed on the shooter) or bounce off; stuck ones stay until their
  block changes, and the player's own can be picked up.
- **Snowballs and eggs** (`EntitySnowball`, `EntityEgg`): thrown where the
  player looks, they fly like arrows and break on the first block or entity in
  their way. What they hit takes a hit of 0, so mobs flinch and are knocked
  back while the player feels nothing. One egg in 8 hatches a chicken, and one
  of those in 32 hatches four. Eggs aren't saved, as Beta has no name for them.
- **Using items** (`onItemUse`, then `onItemRightClick`): flint and steel lights
  the face it's used on, hoes till dirt and grass, bone meal grows saplings,
  ripens wheat and plants grass and flowers on grass, and a record plays in an
  empty jukebox until the jukebox is used or broken, which throws it out. Food
  heals (soup leaves its bowl); buckets take still sources and pour flowing
  ones, aimed by their own 5-block ray from the eyes.
- **Inventory**: clicks and crafting act at once.
- **Signs**: the editor's text is stored on the sign and saved with its chunk;
  a broken sign's text goes with it.

- **Particles** (`World.spawnParticle`): the world hands the particles it
  spawns to the session within 16 blocks of the player, as `RenderGlobal`
  does: a snowball's or egg's eight flecks of the snowball icon where it
  breaks, bubbles behind arrows, snowballs, eggs and fireballs under water, a
  fireball's smoke, a boat's wake, a furnace cart's smoke, a bite's bubbles
  and splashes, the splashes off a shaking wolf, and the smoke of water
  emptied in the Nether, and the smoke (with a fizz) of lava meeting water or
  flowing over a block. A boat or minecart just hit rocks as `RenderBoat`
  and `RenderMinecart` roll it (Beta's multiplayer client never does: it
  has no damage to rock with). A wolf tilts its head at a bone (or pork, tame)
  and sways as it shakes itself dry, drawn darker while wet; in multiplayer
  the shake follows the server's status 8, with no tilt, as Beta's client
  has no target to watch. A powered creeper glows in a second, additive pass
  of `armor/power.png`, in both modes. A note block's note rises from it
  (`EntityNoteFX`, coloured round the hue by pitch), in both modes.

## Built-in mods

SinglePlayerCommands 2.11 runs in native singleplayer worlds. Its commands, typed in
chat, act on this world directly, and its settings reach the player's movement and the
world's ticks (`local_world/commands`). HowManyItems' cheat buttons give items and set
the time, rain and health here directly too. See
[HowManyItems and SinglePlayerCommands](HOWMANYITEMS_AND_SPC.md).

## Known gaps

- In multiplayer, moving blocks collide on the frame clock rather than the
  tick.
- The player's movement runs in Oxide's movement code on its own 20 Hz clock;
  the world applies the falls and drowning it finds in its next tick, and takes
  its `ySize` (the eye dip) for the eyes. In multiplayer a dead player's body stays where it fell.
- Populating, lighting and reading saved chunks still run on the game thread.
- Tried in the game window so far: Nether travel, signs, slimes, pistons and
  note blocks, mob animation and death, and the inventory screen. The rest is
  checked only by tests.

## Checks

- A world for trying things by hand: `cargo test --release -p oxide-client
  build_test_world -- --ignored` writes "Oxide Test World" to the saves folder
  (or `OXIDE_TEST_WORLD`), and won't replace one already there. It's a flat,
  walled area at spawn with chests of kits and signed stations: Nether
  portals, a bed and blocks to use, redstone, TNT, falling blocks, a farm, a
  squid pool and lava, an animal pen, and monster cells and a ghast just
  behind the spawn (monsters over 32 blocks from the player despawn now and
  then, as in Beta).

- `local_world::tests::new_world_is_built_mined_and_saved`: a new
  world spawns on sand with the player clear; a mined block is removed, a
  placed stone uses one item, and both survive saving and reopening, with the
  player and inventory. Then an item is picked up after its delay, sand falls
  and lands, a thrown item is saved, hits respect invulnerability and armour,
  lava burns, death scatters the inventory, respawning starts afresh, a chest
  keeps and scatters its contents, and a lit furnace keeps its contents.
- `world_tiles::tests`: a furnace smelts with its fuel and round-trips.
- `world_save` tests: chunks, unknown NBT and the `Data.Player` round trip.
- With a Java-written world in `OXIDE_BETA_WORLD` (ignored tests):
  generation, decoration and lighting match Java block for block, and chunks
  round-trip field for field. `nether::tests::nether_chunks_match_java`
  needs a world a Java server made with the Nether (`.local/vanilla-test/world`):
  undecorated terrain matches exactly, decorated chunks 99.998%, the rest from
  the unseeded spawn walk.

- 2026-11-12: boats and minecarts block mob spawns like other solid entities.
  Nether decoration continues from the random state left by the last generated
  chunk the world took, as Beta's shared hellRNG does; chunks generated ahead on
  the worker thread no longer disturb it, so a seed decorates the same way on
  every run. Pumpkins face the player when placed; redstone dust and seeds
  need air; a piston placed overhead but more than two blocks off faces
  sideways. Shift-clicking out of a crafting grid or armour slot fills the
  inventory from its first slot.
