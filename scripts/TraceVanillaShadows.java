// Numeric shadow properties from the SHA-1 checked original Beta 1.7.3 JAR.
// Compile alongside ExportBetaReference.java; run with the original JAR and libraries
// on the classpath. Arguments: original-client.jar mappings.tiny output.json.
import java.nio.file.*;
import java.security.*;
import java.util.*;
import org.objectweb.asm.*;
import sun.misc.Unsafe;

public class TraceVanillaShadows {
    public static void main(String[] args) throws Exception {
        StringBuilder hash = new StringBuilder();
        for (byte b : MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Path.of(args[0]))))
            hash.append(String.format("%02x", b & 255));
        if (!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))
            throw new IllegalArgumentException("Wrong vanilla client");
        String owner = "";
        for (String line : Files.readAllLines(Path.of(args[1]))) {
            String[] p = line.split("\t", -1);
            if (p[0].equals("c")) {
                owner = p[2].replace('/', '.');
                ExportBetaReference.classes.put(p[1].substring(p[1].lastIndexOf('/') + 1), owner);
            } else if (p.length > 4 && (p[1].equals("f") || p[1].equals("m")))
                ExportBetaReference.members.put(owner + "/" + p[3], p[4]);
        }
        Object[] blocks = (Object[])ExportBetaReference.get(ExportBetaReference.cls("Block"), "blocksList");
        List<Object> normal = new ArrayList<>();
        for (int id = 0; id < blocks.length; id++)
            if (blocks[id] != null && (Boolean)ExportBetaReference.call(blocks[id], "renderAsNormalBlock")) normal.add(id);
        Object manager = ExportBetaReference.get(ExportBetaReference.cls("RenderManager"), "instance");
        List<Object> renderers = new ArrayList<>();
        for (String name : new String[]{"Item", "Painting", "Arrow", "Snowball", "Egg", "Fireball", "Fish", "TNTPrimed", "FallingSand", "Minecart", "Boat", "Creeper", "Skeleton", "Spider", "GiantZombie", "Zombie", "Slime", "Ghast", "PigZombie", "Pig", "Sheep", "Cow", "Chicken", "Squid", "Wolf"}) {
            Object entity = ExportBetaReference.cls("Entity" + name).getConstructor(ExportBetaReference.cls("World")).newInstance((Object)null);
            if (name.equals("Slime")) ExportBetaReference.call(entity, "setSlimeSize", 4);
            Object renderer = ExportBetaReference.call(manager, "getEntityRenderObject", entity);
            renderers.add(ExportBetaReference.map("entity", name, "radius", ExportBetaReference.get(renderer, "shadowSize"), "strength", ExportBetaReference.get(renderer, "field_194_c"), "offset", ExportBetaReference.call(entity, "getShadowSize")));
        }
        // Execute the original private projection method. Only World brightness
        // is stubbed; Tessellator writes its actual packed float/byte vertices.
        ClassWriter cw = new ClassWriter(0);
        Class<?> world = ExportBetaReference.cls("World");
        cw.visit(Opcodes.V1_8, Opcodes.ACC_PUBLIC, "ShadowWorldProbe", null, world.getName().replace('.', '/'), null);
        cw.visitField(Opcodes.ACC_PUBLIC, "brightness", "F", null, null).visitEnd();
        String lightMethod = ExportBetaReference.members.get(ExportBetaReference.cls("IBlockAccess").getName() + "/getLightBrightness");
        MethodVisitor mv = cw.visitMethod(Opcodes.ACC_PUBLIC, lightMethod, "(III)F", null, null);
        mv.visitCode(); mv.visitVarInsn(Opcodes.ALOAD, 0); mv.visitFieldInsn(Opcodes.GETFIELD, "ShadowWorldProbe", "brightness", "F");
        mv.visitInsn(Opcodes.FRETURN); mv.visitMaxs(1, 4); mv.visitEnd(); cw.visitEnd();
        Class<?> probeClass = new ClassLoader(TraceVanillaShadows.class.getClassLoader()) {
            Class<?> create(byte[] bytes) { return defineClass("ShadowWorldProbe", bytes, 0, bytes.length); }
        }.create(cw.toByteArray());
        java.lang.reflect.Field uf = Unsafe.class.getDeclaredField("theUnsafe"); uf.setAccessible(true);
        Object probe = ((Unsafe)uf.get(null)).allocateInstance(probeClass);
        ExportBetaReference.field(manager.getClass(), "worldObj").set(manager, probe);
        Object renderer = ExportBetaReference.cls("RenderEntity").getConstructor().newInstance();
        ExportBetaReference.call(renderer, "setRenderManager", manager);
        Class<?> tessClass = ExportBetaReference.cls("Tessellator");
        Object tess = ExportBetaReference.get(tessClass, "instance");
        ExportBetaReference.field(tessClass, "convertQuadsToTriangles").setBoolean(null, false);
        List<Object> projections = new ArrayList<>();
        for (float radius : new float[]{0.15F, 0.5F, 1F, 3F})
            for (float offset : new float[]{0F, 0.125F, 0.9F})
                for (int level : new int[]{4, 10, 15}) {
                    float dark = 1F - level / 15F;
                    float brightness = (1F - dark) / (dark * 3F + 1F) * 0.95F + 0.05F;
                    probeClass.getField("brightness").setFloat(probe, brightness);
                    ExportBetaReference.call(tess, "startDrawingQuads");
                    ExportBetaReference.call(renderer, "renderShadowOnBlock", blocks[1], 0.25D, 1D + (double)offset, 0.625D,
                        8, 1, 8, 0.8F, radius, -8D, 0D, -8D);
                    int[] raw = (int[])ExportBetaReference.get(tess, "rawBuffer");
                    int length = ((Number)ExportBetaReference.get(tess, "rawBufferIndex")).intValue();
                    List<Object> vertices = new ArrayList<>();
                    for (int i = 0; i < length; i += 8) {
                        List<Object> v = new ArrayList<>();
                        for (int j = 0; j < 5; j++) v.add(Float.intBitsToFloat(raw[i+j]));
                        v.add((raw[i+5] >>> 24) & 255); vertices.add(v);
                    }
                    ExportBetaReference.field(tessClass, "isDrawing").setBoolean(tess, false);
                    projections.add(ExportBetaReference.map("radius", radius, "offset", offset, "light", level, "vertices", vertices));
                }
        Files.writeString(Path.of(args[2]), ExportBetaReference.json(ExportBetaReference.map("client_sha1", hash.toString(), "normal_blocks", normal, "renderers", renderers, "projections", projections)) + "\n");
    }
}
