# Beta 1.7.3 compatibility

Target: vanilla Java Minecraft Beta 1.7.3, network protocol 14. Oxide has no
runtime or build dependency on mc173. Historical upstream checkouts are optional
research inputs. This release targets multiplayer interaction; the diagnostic
preview is not a survival server running inside the client.

## Registry and evidence

`data/beta-reference.json` contains the executed Java numeric definitions:
96 registered non-air blocks (IDs 1–96), 202 registered item slots (96 block
items, 104 ordinary items at 256–359, and records 2256–2257), every defined tool's
speed/harvest matrix, sixteen state bounds/texture entries per block, 151
crafting recipes and 10 smelting recipes. Air is added explicitly in the
compatibility inventory. Absent IDs are reserved/unregistered, not silently
invented features. Recipe ingredient damage -1 is a wildcard; shaped recipes
also allow offset/mirroring according to the vanilla crafting matcher.

The client JAR SHA-1 is `43db9b498cb67058d2e12d394e6507722e71bb45`, matched to
[Mojang's version metadata](https://piston-meta.mojang.com/v1/packages/44f6969326bd45aa00dcd3c4ca3a7c05ebb24c04/b1.7.3.json).
The JAR, decompiled sources and assets stay outside version control. Numeric
facts are exported by `scripts/ExportBetaReference.java`; it supports either an
obfuscated client plus Tiny v2 named/client mappings or a named client. Run with
Java 11 or later. Mapping files and any required reference libraries are supplied
locally. The exporter does not execute a game loop or require a graphics display.

```bash
mkdir -p .local/reference
javac -d .local/reference scripts/ExportBetaReference.java
java -cp '.local/reference:/path/to/beta-client.jar:/path/to/libraries/*' ExportBetaReference /path/to/mappings.tiny .local/reference/beta.json
```

The checked-in reference adds the official provenance fields. Regenerate the
human-reviewable inventory after reviewing changes to that reference:

```bash
python3 scripts/build-beta-catalog.py
```

`data/beta-compatibility.json` records every block, item, namespaced entity,
recipe and raw block metadata value, and keeps vanilla and Oxide features
separate. The CSV is a compact inventory. All sixteen raw metadata values are
represented even when a value is undefined or never occurs naturally. Item
damage ranges, dye/wool/species variants, durability thresholds, and map IDs are
listed separately. Entity metadata indices/types and bit meanings are included.
Context-dependent shapes and bounds set by Java ray/selection overrides (for
example ladders, torches and cacti) are handled in Oxide's shape code rather
than assuming the exported `setBlockBoundsBasedOnState` result is sufficient.

## Status vocabulary

| Status | Meaning |
| --- | --- |
| missing | No Oxide runtime path |
| partial | Some behavior, model, environment or UI work remains |
| implemented | Working runtime path with focused checks; full Java parity not established |
| verified | The particular definition or property was checked against the identified Java reference |

Status is per feature. For example, a block's numeric hardness can be verified
while its rendered model remains partial. Neither passing Rust unit tests nor
joining a server makes every block or recipe verified. The live vanilla
interaction fixture covers a representative stone/place/mine/drop/durability/
chest transaction sequence; it is not exhaustive Java differential testing.

## Intentional Oxide behavior

- Multiplayer placement and completed breaks predict terrain and reconcile
  with server updates. Placement inventory changes come from the server, and
  container click results commit after a matching server acceptance.
- Containers use vanilla panels and slot ownership. Only one transaction is
  outstanding at once; closing waits for its acknowledgement.
- The main title uses the classic stone-block logo at rest, without its original
  entrance animation or random splash. Multiplayer includes a username field.
- Profile-gated Hydra flight, deterministic diagnostic terrain, model galleries,
  screenshots and development colors are Oxide tools.
- Background chunk meshing and bounded GPU uploads are implementation choices;
  they do not change received block IDs or metadata.

## Compatibility limits

- Offline-mode protocol 14 servers are supported. Legacy online-mode account
  authentication and other protocol versions are missing. Chat input and slash
  commands support server-specific authentication plugins.
- Server plugins may deny or alter digging, drops, reach, durability, containers
  and placement. Server results always take precedence; the registry describes
  the vanilla baseline, not plugin behavior.
- Static shapes, fluid movement, ladders, cobweb/soul sand slowdown and survival
  interactions are implemented. Moving piston tile entities, entity pushing,
  special-renderer lighting and some object animation details remain incomplete. Standard
  flat/smooth lighting and seed-based biome tint are implemented; see
  [lighting verification and limits](LIGHTING.md). Water has animated
  transparent surfaces; underwater fog/overlay and lava animation remain partial.
- Plant lighting checks and some uncommon placement conditions are left to the
  server. Chunk-edge placement preflight is conservative while nearby chunks
  are absent. Placement metadata ultimately comes from the server.
- Beds send/receive sleep and wake state but lack the full sleeping camera pose.
  Personal inventory, armor and crafting screens work with exported recipes.
  Specialized furnace Shift transfers, tooltips and drag distribution remain
  incomplete; server resynchronization resolves rejected predictions.
- Byte entity metadata is retained. Other wire metadata types are consumed
  correctly but not yet stored for rendering. Boats, minecarts, signs, paintings
  and the protocol-14 object roster now have dedicated textured renderers; see
  [special rendering evidence and limits](SPECIAL_RENDERING.md).
- Feedback covers cracks, selection, debris, local legacy sounds and common
  server effects, plus torch/fire/portal ambient particles and animated fire/portal
  textures. Full particle coverage and spatial audio parity remain partial.
- Local previews have no ticking, loot, crafting, durability, saves or vanilla
  world generation. These are multiplayer server responsibilities in this scope.

See [interaction behavior and checks](INTERACTIONS.md) for implementation details
and commands. The machine-readable registry records the remaining gaps explicitly.
See [player movement, survival and combat](PLAYER_PARITY.md) for the 240-sample
original Java movement comparison, knockback, air and death/respawn coverage.

## Latest rendering/UI evidence

The 2026-11-04 vanilla server fixture `vanilla_chat_drop_crafting_and_armor`
passed chat echo, player window 0 click acceptance, log-to-plank crafting and
ingredient consumption, diamond helmet equip, and Q drop count correction. GPU
snapshots cover title/multiplayer/pause/chat/inventory screens, transparent water,
cutout leaves, held string, and the mob gallery. Cuboid dimensions/UVs and walk
formulae were checked against the local Java source; special mob events and all
animation states are not exhaustively verified.

The [model mapping check](MODEL_MAPPING.md) adds an original-client cuboid oracle:
144 normal/mirrored/inflated/rotated cases, all six block-face orientations and
GPU comparisons from six directions. Skinned entity, portrait and hand cuboids
are independent of terrain face ordering; complete special model geometry and
animation parity remain separate work.
