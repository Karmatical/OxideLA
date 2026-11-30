# Arm swing and equip parity

The first-person hand and player models always use Java Beta 1.7.3's
eight-tick (0.4 second) swing. For compatibility with older Oxide launchers,
the client accepts the former `--animation-preset` argument without changing
the timing.

RetroMCP's `Minecraft.clickMouse`, `EntityPlayer.swingItem`,
`EntityLiving.getSwingProgress`, and `ItemRenderer` establish these rules:

- An accepted click restarts the swing at counter -1, including rapid clicks.
- Held attack repeats every five simulation ticks. Missing in air imposes a
  ten-tick miss delay. Right-click resets the shared repeat cadence.
- Successful placement or block activation swings; unsuccessful ordinary tool
  use against a block does not. Held use repeats every five ticks.
- Equip progress updates at 20 Hz by at most 0.4 per tick, with previous/current
  interpolation. A consumed placement stack that still contains items resets
  the equip progress. Ordinary durability updates do not lower the held tool.
- The hand uses Java's sine lookup, rotation order and angles. It receives the
  camera's existing walking bob and hurt effect; the extra procedural breathing
  and walking sway have been removed. The fishing rod's 180-degree rotation is
  taken from the existing original-client equipment flags.
- The local third-person model samples the same swing progress as the hand.

## Original-client evidence

`scripts/TraceVanillaHand.java` instruments the checksum-verified original client
JAR (`43db9b498cb67058d2e12d394e6507722e71bb45`) using RetroMCP mappings.
It intercepts GL matrix operations and final draw calls, substitutes constant
world brightness, and leaves the original transform/equip calculations intact.
`data/vanilla-hand.json` contains 108 matrices for empty hand, stone, diamond
pickaxe and fishing rod across nine swing fractions and three equip fractions,
plus 32 equip ticks covering startup, item change, placement and tool wear.
Rust compares all matrices within 0.00001 and equip values within 0.000001.
The existing 156 original swing-state samples also remain covered.

Additional tests check held-click timing at 30/60/144 FPS, air-miss throttling,
use-trigger decisions and absence of additional procedural idle motion. GPU
checks cover the HUD/first-person arm and held item, remote and armored local
third-person swings, and interaction feedback.

```powershell
$asmJars = (Get-ChildItem .local/retromcp/b1.7.3/libraries/org/ow2/asm -Recurse -Filter '*.jar' | Select-Object -ExpandProperty FullName) -join ';'
New-Item -ItemType Directory -Force .local/hand-oracle | Out-Null
javac -cp $asmJars -d .local/hand-oracle scripts/TraceVanillaCombatCamera.java scripts/TraceVanillaHand.java
java -cp ".local/hand-oracle;$asmJars" TraceVanillaHand .local/retromcp/b1.7.3/jars/minecraft.jar .local/retromcp/b1.7.3/libraries .local/retromcp/b1.7.3/conf/mappings.tiny data/vanilla-hand.json
cargo test --locked -p oxide-client
```

These checks establish the ordinary arm/held-item transform and sampled state
transitions, not full screenshot equivalence. The special two-handed map pose
is not covered. Inventory consumption remains server-authoritative, so the
last item's disappearance can still depend on the inventory acknowledgement.
Java compares held stacks by object identity; Oxide uses the hotbar slot the
shown stack came from instead. Switching to an identical stack in another slot
therefore keeps the item up for one tick, then lowers and raises it, as Beta's
unchanged `equippedItemSlot` does. Server slot replacements in the same slot
keep the item up.
