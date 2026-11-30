# Beta clipped chunk fixture

`beta-clipped-chunks.bin` contains synthetic packet 0x33 updates followed by
keepalives. `scripts/TraceVanillaClippedChunks.java` generates them using the
original Beta 1.7.3 server's `hi.a(byte[], int, int, int, int, int, int, int)`
(`Chunk.getChunkData`) with synthetic block IDs and nibble arrays. No server
classes or world data are included.

The wrapper follows `dj.c(int, int, int, int, int, int)` (`World.getChunkData`):
allocate for the requested dimensions, clip Y to 0..128, append each chunk's
blocks/metadata/block light/sky light, and leave the unused allocation padded.
Packet dimensions retain the requested height. Cases cover height 256, upper
and lower clipping, odd clipped height, wholly excluded regions, and multiple
columns and chunks.

Regenerate from the repository root with a locally supplied original server JAR:

```powershell
javac -classpath path/to/minecraft_server.jar -d .local/chunk-height-fix scripts/TraceVanillaClippedChunks.java
java -cp '.local/chunk-height-fix;path/to/minecraft_server.jar' TraceVanillaClippedChunks crates/oxide-client/tests/fixtures/beta-clipped-chunks.bin
cargo test --locked -p oxide-client vanilla_clipped_chunk
```
