// Execute RetroMCP's remapped Beta classes. Emits data, never game code or assets.
// Classpath: minecraft/jars/deobfuscated.jar and the RetroMCP workspace libraries.
import java.nio.file.*;
import java.security.*;
import java.lang.reflect.*;
import net.minecraft.src.*;

public class TraceVanillaSounds {
    public static void main(String[] args) throws Exception {
        StringBuilder hash = new StringBuilder();
        for (byte b : MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))
            hash.append(String.format("%02x", b & 255));
        if (!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))
            throw new IllegalArgumentException("Wrong vanilla client");
        StringBuilder out = new StringBuilder("{\"client_sha1\":\"" + hash + "\",\"blocks\":[\n");
        boolean first = true;
        for (Block block : Block.blocksList) if (block != null) {
            if (!first) out.append(",\n");
            first = false;
            StepSound s = block.stepSound;
            out.append("{\"id\":" + block.blockID + ",\"step\":\"" + s.func_1145_d()
                + "\",\"break\":\"" + s.stepSoundDir() + "\",\"volume\":" + s.getVolume()
                + ",\"pitch\":" + s.getPitch() + "}");
        }
        // SoundPool removes every trailing digit, including multi-digit variants.
        SoundPool pool = new SoundPool();
        pool.addSound("mob/test12.ogg", new java.io.File("test12.ogg"));
        if (pool.getRandomSoundFromSoundPool("mob.test") == null)
            throw new AssertionError("Unexpected SoundPool grouping");
        out.append("\n],\"entities\":[\n");
        int[] ids = {50,51,52,53,54,55,56,57,90,91,92,93,94,95};
        String[] names = {"Creeper","Skeleton","Spider","GiantZombie","Zombie","Slime","Ghast","PigZombie","Pig","Sheep","Cow","Chicken","Squid","Wolf"};
        for (int i = 0; i < ids.length; i++) {
            Object entity = Class.forName("net.minecraft.src.Entity" + names[i]).getConstructor(World.class).newInstance((Object)null);
            Field rng = Entity.class.getDeclaredField("rand");
            rng.setAccessible(true);
            rng.set(entity, new java.util.Random(173));
            if (i > 0) out.append(",\n");
            out.append("{\"id\":" + ids[i]);
            for (String kind : new String[]{"Living", "Hurt", "Death"}) {
                Method method = EntityLiving.class.getDeclaredMethod("get" + kind + "Sound");
                method.setAccessible(true);
                Object value = method.invoke(entity);
                out.append(",\"" + kind.toLowerCase() + "\":" + (value == null ? "null" : "\"" + value + "\""));
            }
            Method volume = EntityLiving.class.getDeclaredMethod("getSoundVolume");
            volume.setAccessible(true);
            out.append(",\"volume\":" + volume.invoke(entity) + ",\"talk_interval\":" + ((EntityLiving)entity).getTalkInterval() + "}");
        }
        out.append("\n]}\n");
        Files.write(Paths.get(args[1]), out.toString().getBytes("UTF-8"));
    }
}
