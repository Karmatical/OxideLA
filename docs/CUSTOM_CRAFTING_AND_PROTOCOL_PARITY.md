# Custom crafting and Beta packet compatibility

Oxide decoded server crafting slots correctly, then overwrote the result with
its local vanilla recipe lookup. A log-to-diamonds recipe could disappear or
become planks before the result click was encoded, causing a server rejection.
The same overwrite affected servers that explicitly disabled a vanilla recipe.

Beta protocol 14 has no recipe catalogue packet. Servers publish their results
through `Packet103SetSlot` (0x67) and `Packet104WindowItems` (0x68). Oxide now
preserves those results, including empty results, until the ingredient grid
changes. Vanilla prediction remains available for ingredient edits. Result clicks
use the server's item ID, count and damage. Rollback restores prior authoritative
results and protects newer corrections. The player grid also retains updates
received before its GUI opens.

Other verified fixes:

- Cursor updates use signed window ID -1 regardless of the slot field, matching
  `NetClientHandler.func_20088_a`.
- Full window-0 inventory updates also update the shared player slots visible in
  an open container. Revision tracking protects them from stale click rollback.
- Rejected transactions are acknowledged only for window 0 or the current
  container, matching `NetClientHandler.func_20089_a`.
- `Packet52MultiBlockChange` uses an unsigned 16-bit count. Counts above 32767
  no longer cause a disconnect. Out-of-height block updates are consumed and
  ignored without changing the supported world height or corrupting framing.
- Modified UTF-8 window titles preserve embedded NULs and supplementary Unicode;
  lone Java surrogates display a replacement glyph instead of disconnecting.
- Zero-strength explosion packets no longer cause an unnecessary disconnect.

## Java verification

The reference is the user's original Beta 1.7.3 client, SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`, and the local RetroMCP classes.
`scripts/TraceVanillaNetwork.java` executes the original packet serializers and
`NetClientHandler`/`Container` code. It generates only synthetic packet bytes:

- A custom log-to-diamonds result in both the player grid and workbench, followed
  by an unrelated slot update. The original Java handler retains the result.
- Original Java result-click packets, compared byte for byte with Oxide's output.
- Every one of the 50 registered client-bound packet types, each followed by a
  keepalive. Oxide checks the exact consumed length and next-packet alignment.
- Mixed metadata types, modified UTF-8 titles, signed action-number wraparound,
  cursor sentinels, a 32768-entry block batch and an above-height block update.

Numeric/raw fixtures live under `crates/oxide-client/tests/fixtures/network/`.
They contain no game code, assets, player data or server captures.

```powershell
# Compile alongside the existing inventory oracle classes and RetroMCP runtime.
javac -cp $oracleCp -d .local/retromcp/trace/inventory scripts/TraceVanillaNetwork.java
java -cp $oracleCp TraceVanillaNetwork path/to/original-client.jar crates/oxide-client/tests/fixtures/network
cargo test --locked -p oxide-client
```

This verifies packet framing and the covered handler behavior, rather than every
possible value or server plugin. Custom results still require the server to send
standard Beta slot updates; Oxide cannot infer undisclosed recipe definitions.
Testing on the user's live custom-recipe server remains outstanding.
