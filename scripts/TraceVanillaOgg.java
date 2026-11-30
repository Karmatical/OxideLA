import java.io.*;
import java.nio.file.*;
import paulscode.sound.SoundBuffer;
import paulscode.sound.codecs.CodecJOrbis;

/** Decode user-owned audio with the launcher's original 20101023 codec. */
public final class TraceVanillaOgg {
    public static void main(String[] args) throws Exception {
        Path root = Paths.get(args[0]);
        Path output = Paths.get(args[1]);
        Files.createDirectories(output);
        try (java.util.stream.Stream<Path> paths = Files.walk(root)) {
            paths.filter(p -> p.toString().endsWith(".ogg")).sorted().forEach(p -> {
                try {
                    CodecJOrbis codec = new CodecJOrbis();
                    if (!codec.initialize(p.toUri().toURL())) throw new IOException("initialize");
                    SoundBuffer buffer = codec.readAll();
                    String name = root.relativize(p).toString().replace('\\', '/');
                    Path pcm = output.resolve(name + ".pcm");
                    Files.createDirectories(pcm.getParent());
                    Files.write(pcm, buffer.audioData);
                    System.out.println(name + "\t" + buffer.audioFormat.getChannels() + "\t" +
                        (int)buffer.audioFormat.getSampleRate() + "\t" + buffer.audioData.length / 2);
                    codec.cleanup();
                } catch (Exception e) { throw new RuntimeException(p.toString(), e); }
            });
        }
    }
}
