// Numeric reference only. Compile against the SHA-1 checked original client.
// Overrides supply a collision-free medium or a flat floor; the original
// EntityLiving heading/ladder/drag and Entity.moveFlying routines execute.
import java.lang.reflect.Field;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.security.MessageDigest;
import sun.misc.Unsafe;

public final class TraceVanillaMovement {
    public static class ReferenceWorld extends fd {
        public int ground;
        public ReferenceWorld() { super((fd)null, (xa)null); }
        @Override public int a(int x, int y, int z) { return ground; }
    }

    public static class Probe extends ls {
        public int medium;
        public boolean ladder, sneak, floor;
        public Probe() { super((fd)null); }
        @Override public boolean ag() { return medium == 1; }
        @Override public boolean ah() { return medium == 2; }
        @Override public boolean p() { return ladder; }
        @Override public boolean t() { return sneak; }
        @Override public void b(double x, double y, double z) {
            if (floor && y < 0 && aN + y <= 1) {
                y = 1 - aN;
                aQ = 0;
                aX = true;
            } else {
                aX = false;
            }
            aM += x; aN += y; aO += z;
            aW.a += x; aW.d += x;
            aW.b += y; aW.e += y;
            aW.c += z; aW.f += z;
        }
        public void jump() { R(); }
    }

    public static void main(String[] args) throws Exception {
        byte[] digest = MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
        StringBuilder hash = new StringBuilder();
        for (byte b : digest) hash.append(String.format("%02x", b & 255));
        if (!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))
            throw new IllegalArgumentException("Expected the verified vanilla b1.7.3 JAR");
        Field field = Unsafe.class.getDeclaredField("theUnsafe");
        field.setAccessible(true);
        Unsafe unsafe = (Unsafe)field.get(null);
        java.io.PrintStream output = System.out;
        System.setOut(System.err);
        Class.forName("uu"); // Registry startup logs are not CSV records.
        System.setOut(output);
        System.out.println("scenario,tick,x,y,z,vx,vy,vz");
        for (String scenario : new String[]{"air", "coast", "walk", "ice", "sneak", "jump", "water_swim", "water_sink", "lava_swim", "lava_sink", "ladder_fall", "ladder_sneak"}) {
            Probe p = (Probe)unsafe.allocateInstance(Probe.class);
            ReferenceWorld world = (ReferenceWorld)unsafe.allocateInstance(ReferenceWorld.class);
            world.ground = scenario.equals("ice") ? 79 : 1;
            p.aI = world;
            p.medium = scenario.startsWith("water") ? 1 : scenario.startsWith("lava") ? 2 : 0;
            p.ladder = scenario.startsWith("ladder");
            p.sneak = scenario.equals("sneak") || scenario.equals("ladder_sneak");
            p.floor = scenario.equals("walk") || scenario.equals("ice") || scenario.equals("sneak") || scenario.equals("jump");
            p.aX = p.floor;
            p.aM = 8.5; p.aN = p.floor ? 1 : 6; p.aO = 4.5;
            if (p.ladder) p.aQ = -1;
            if (scenario.equals("coast")) { p.aP = 0.004; p.aR = 0.003; }
            unsafe.putObject(p, unsafe.objectFieldOffset(sn.class.getField("aW")), unsafe.allocateInstance(eq.class));
            p.aW.a = p.aM - 0.3; p.aW.d = p.aM + 0.3;
            p.aW.b = p.aN; p.aW.e = p.aN + 1.8;
            p.aW.c = p.aO - 0.3; p.aW.f = p.aO + 0.3;
            for (int tick = 1; tick <= 20; tick++) {
                if (scenario.endsWith("swim")) p.aQ += (double)0.04F;
                if (scenario.equals("jump") && tick == 1) p.jump();
                float forward = p.floor || scenario.endsWith("swim") ? 1 : 0;
                if (p.sneak) forward *= 0.3F;
                forward *= 0.98F;
                p.a_(0, forward);
                System.out.println(scenario+","+tick+","+p.aM+","+p.aN+","+p.aO+","+p.aP+","+p.aQ+","+p.aR);
            }
        }
    }
}
