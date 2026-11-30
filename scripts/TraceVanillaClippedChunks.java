import java.io.*;
import java.nio.file.*;
import java.util.Arrays;
import java.util.zip.DeflaterOutputStream;

// Compile against the user's unmodified Beta 1.7.3 minecraft_server.jar.
// hi is Chunk; a(byte[],...) is the original getChunkData implementation.
// The clipping/allocation/iteration below follows dj.c (World.getChunkData).
public class TraceVanillaClippedChunks {
    public static void main(String[] args) throws Exception {
        try (DataOutputStream out = new DataOutputStream(Files.newOutputStream(Path.of(args[0])))) {
            for (int[] bounds : new int[][] {{0,256,2}, {126,4,2}, {127,3,2}, {-2,4,2}, {128,4,2}, {-4,4,2}, {32767,4,2}, {0,256,16}, {120,16,16}}) {
                int y = bounds[0], height = bounds[1], start = Math.max(0,y), end = Math.min(128,y+height);
                int width = bounds[2];
                byte[] data = new byte[width * height * width * 5 / 2];
                int offset = 0;
                if (end > start) {
                    for (int cx = -1; cx <= 0; cx++) {
                        for (int cz = 0; cz <= 1; cz++) {
                            hi chunk = new hi(null, new byte[32768], cx, cz);
                            for (int i = 0; i < 32768; i++) chunk.b[i] = (byte)((i/128+i%128)%41);
                            Arrays.fill(chunk.e.a, (byte)0x21); // metadata
                            Arrays.fill(chunk.g.a, (byte)0x65); // block light
                            Arrays.fill(chunk.f.a, (byte)0xa9); // sky light
                            offset = chunk.a(data, cx == -1 ? 15 : 0, start, cz == 0 ? 15 : 0,
                                cx == -1 ? 16 : width-1, end, cz == 0 ? 16 : width-1, offset);
                        }
                    }
                }
                ByteArrayOutputStream compressed = new ByteArrayOutputStream();
                try (DeflaterOutputStream zlib = new DeflaterOutputStream(compressed)) { zlib.write(data); }
                out.writeByte(51); out.writeInt(-1); out.writeShort(y); out.writeInt(15);
                out.writeByte(width-1); out.writeByte(height-1); out.writeByte(width-1);
                out.writeInt(compressed.size()); out.write(compressed.toByteArray());
                out.writeByte(0); // following keepalive
            }
        }
    }
}
