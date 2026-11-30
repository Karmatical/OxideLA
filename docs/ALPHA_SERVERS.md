# Alpha 1.2.6 and Beta 1.1_02 servers

Oxide also joins vanilla Alpha 1.2.6 servers (protocol 6) and Beta 1.1_02 servers
(protocol 8), such as AlphaPlace. Behaviour here was checked against both versions'
client and server sources.

## Joining

Add and Edit Server set a server's version: Auto, Beta 1.1_02 or Alpha 1.2.6, saved
as `version` in `servers.json`. The featured AlphaPlace entry is Beta 1.1_02: it
answers Beta 1.7.3's handshake, then turns protocol 14 away.

Auto, which Direct Connect also uses, starts with Beta's handshake. An Alpha server
cannot read its UTF-16 name and drops the connection (logging `Bad packet id`), or
answers in Java UTF; either way the client connects again speaking Alpha. Beta
servers answer as before. A server that closes without answering gets the Alpha
attempt too, and the error comes from that. A server that kicks Alpha's login with
`Outdated client!` (vanilla Beta 1.1_02) gets a third attempt as Beta 1.1_02. The
web build's WebSocket bridge works the same way.

`net/protocol/alpha.rs` is Alpha's codec; packets laid out as in Beta go through
Beta's decoder. `net/protocol/beta11.rs` reuses both. `net/network/alpha.rs` holds
what an Alpha session does differently.

## Beta 1.1_02

Beta 1.1_02 plays by Alpha 1.2.6's rules: the same movement, mining, tools and
durabilities, recipes, item matching and look (`Version::alpha_rules`). Its packets
are Alpha's (Java UTF strings, no entity metadata, the dig stream below, sneaking as
Packet 18) except that the server keeps the inventory, as Beta 1.7.3's does: windows
are packets 100 to 106 without shift-click, set-slot and click stacks carry one byte
of damage, and signs travel as Packet 130.

## Alpha keeps the inventory on the client

Alpha servers take the client's word for the inventory:

- All of it (Packet 5: main, crafting grid, armour) is sent every 21 ticks when it
  changed. Pickups (Packet 17) are added by the client, the unseen 37th slot included.
- Crafting uses Alpha's recipes (`data/alpha-recipes.json`, CraftingManager's list),
  without shift-click, and stacks match by item ID alone.
- Chests, furnaces and workbenches open on the client from the tile entities the
  server streams (Packet 59), and changed contents are sent back the same way.
  Thrown items and a closed workbench's grid are sent as Packet 21.
- The held item's ID goes as Packet 16 when it changes. Tools wear by Alpha's
  durabilities: wood and gold 32 uses, stone 64, iron 128, diamond 1024.
- On death the server drops everything, so the client only empties its copy.

The server still decides the world: it breaks a block after enough dig packets
(Packet 14 status 1, one a tick) and places what Packet 15 names. Status 3 only
asks it to resend the block. Beta 1.1_02 mines the same way.

## Alpha's look and feel

- Flat lighting only; the Smooth Lighting option waits for a Beta 1.7.3 server.
- Grass and leaves are coloured by the seed's climate as in Beta, but grass sides
  keep their plain texture with no tinted overlay (`RenderBlocks.renderStandardBlockWithColorMultiplier`).
- Gold tools dig like wood, and shovels are no faster on farmland or soul sand.
- A step up rises the whole half block, dips the view by 0.5 and falls back onto a
  lower block; there is no step while sneaking, and sneaking dips the view 0.2.
- Ladders also count at head height, don't slow sideways movement and don't hold
  a sneaking player. Water and lava are felt across the full width of the body.
- Other players' sneaking, burning and riding arrive as Packet 18 (100–105).
- Chat and signs use Alpha's character set; Alpha's signs travel as tile entities.

## Limits

- Mobs spawn without metadata, so sheep wool and slime size are unknown.
- Alpha only: the fishing rod doesn't wear, and whether a painting fits is
  approximated. Items an Alpha client shows only to itself (a thrown item before the
  server's copy arrives) are not drawn.
- Online-mode servers are not supported.

## Verification

Unit tests cover both codecs, the sync and pickup rules, the dig stream, recipes,
durabilities, movement and the Alpha-to-Beta-1.1_02 retry. `alpha_server_roundtrip`
joins a disposable Alpha 1.2.6 or Beta 1.1_02 server with `Oxide_Alpha` opped and
checks detection, `/give`, placing, timed digging and wear, chest storage, and that
the inventory and the chest's contents survive a rejoin:

```bash
OXIDE_TEST_SERVER=127.0.0.1:25600 cargo test --locked -p oxide-client alpha_server_roundtrip -- --ignored --nocapture
```

Vanilla Beta 1.1_02 can start a new player inside the ground or under water
(`EntityPlayerMP` takes the spawn height before moving its Z), and the test cannot
recover from either; use a world with a dry spawn.
