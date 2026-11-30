// Run only against the verified b1.7.3 client. No game constructors or worlds run.
import java.lang.reflect.*;
import java.lang.invoke.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import sun.misc.Unsafe;

public final class TraceVanillaSwing {
    public static void main(String[] args) throws Throwable {
        byte[] digest = java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
        StringBuilder hash = new StringBuilder();
        for (byte b : digest) hash.append(String.format("%02x", b & 255));
        if (!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected the verified vanilla b1.7.3 JAR");
        List<URL> urls = new ArrayList<>();
        urls.add(Paths.get(args[0]).toUri().toURL());
        try (java.util.stream.Stream<Path> files = Files.walk(Paths.get(args[1]))) {
            files.filter(p -> p.toString().endsWith(".jar")).forEach(p -> {
                try { urls.add(p.toUri().toURL()); } catch (Exception e) { throw new RuntimeException(e); }
            });
        }
        Field unsafeField = Unsafe.class.getDeclaredField("theUnsafe");
        unsafeField.setAccessible(true);
        Unsafe unsafe = (Unsafe) unsafeField.get(null);
        try (URLClassLoader loader = new URLClassLoader(urls.toArray(new URL[0]))) {
            Class<?> playerClass = loader.loadClass("gs");
            Class<?> livingClass = loader.loadClass("ls");
            Object player = unsafe.allocateInstance(loader.loadClass("dc"));
            Method start = playerClass.getDeclaredMethod("J");
            Method tickMethod = playerClass.getDeclaredMethod("f_");
            Constructor<MethodHandles.Lookup> lookupConstructor = MethodHandles.Lookup.class.getDeclaredConstructor(Class.class, int.class);
            lookupConstructor.setAccessible(true);
            MethodHandles.Lookup lookup = lookupConstructor.newInstance(playerClass, -1);
            MethodHandle tick = lookup.unreflectSpecial(tickMethod, playerClass).bindTo(player);
            Method sample = livingClass.getDeclaredMethod("d", float.class);
            Field current = livingClass.getField("X");
            Field previous = livingClass.getField("W");
            Field counter = playerClass.getField("k");
            Field active = playerClass.getField("j");
            System.out.println("scenario,tick,counter,active,previous,current,alpha,sample");
            for (String scenario : new String[]{"single", "restart", "held"}) {
                current.setFloat(player, 0); previous.setFloat(player, 0);
                counter.setInt(player, 0); active.setBoolean(player, false);
                start.invoke(player);
                for (int t = 1; t <= 13; t++) {
                    if ((scenario.equals("restart") && t == 4) || (scenario.equals("held") && (t == 6 || t == 11))) start.invoke(player);
                    // EntityLiving.onEntityUpdate snapshots progress before player tick.
                    previous.setFloat(player, current.getFloat(player));
                    tick.invokeWithArguments();
                    for (float alpha : new float[]{0, 0.25F, 0.5F, 0.75F}) {
                        System.out.println(scenario+","+t+","+counter.getInt(player)+","+active.getBoolean(player)+","+previous.getFloat(player)+","+current.getFloat(player)+","+alpha+","+sample.invoke(player, alpha));
                    }
                }
            }
        }
    }
}
