// Numeric oracle: executes the SHA-1 checked original client, without a GL context.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import sun.misc.Unsafe;

public final class TraceVanillaLighting {
    static Field field(Class<?> type, String name) throws Exception {
        Field f = type.getDeclaredField(name); f.setAccessible(true); return f;
    }
    public static void main(String[] args) throws Exception {
        byte[] digest = java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
        StringBuilder hash = new StringBuilder();
        for (byte b : digest) hash.append(String.format("%02x", b & 255));
        if (!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected vanilla b1.7.3");
        List<URL> urls = new ArrayList<>(); urls.add(Paths.get(args[0]).toUri().toURL());
        try (java.util.stream.Stream<Path> files = Files.walk(Paths.get(args[1]))) {
            files.filter(p -> p.toString().endsWith(".jar")).forEach(p -> { try { urls.add(p.toUri().toURL()); } catch (Exception e) { throw new RuntimeException(e); } });
        }
        Unsafe unsafe = (Unsafe)field(Unsafe.class, "theUnsafe").get(null);
        try (URLClassLoader loader = new URLClassLoader(urls.toArray(new URL[0]))) {
            Class<?> block = loader.loadClass("uu"), provider = loader.loadClass("xa");
            int[] opacity = (int[])field(block,"q").get(null), emission = (int[])field(block,"s").get(null);
            boolean[] diagonal = (boolean[])field(block,"r").get(null);
            List<String> properties = new ArrayList<>(); properties.add("id,opacity,emission,ao_transparent");
            for (int i=0;i<256;i++) properties.add(i+","+opacity[i]+","+emission[i]+","+diagonal[i]);
            Files.write(Paths.get(args[2],"vanilla-light-properties.csv"), properties);
            List<String> brightness = new ArrayList<>(); brightness.add("dimension,level,brightness");
            for (int dimension : new int[]{0,-1}) {
                Object p = loader.loadClass(dimension == 0 ? "rh" : "wd").newInstance();
                Method generate = (dimension == 0 ? provider : p.getClass()).getDeclaredMethod("e"); generate.setAccessible(true); generate.invoke(p);
                float[] table = (float[])field(provider,"f").get(p);
                for (int i=0;i<16;i++) brightness.add(dimension+","+i+","+table[i]);
            }
            Files.write(Paths.get(args[2],"vanilla-brightness.csv"), brightness);
            Class<?> world = loader.loadClass("fd"), info = loader.loadClass("ei");
            List<String> daylight = new ArrayList<>(); daylight.add("dimension,time,rain,angle,sky_subtracted");
            for (int dimension : new int[]{0,-1}) {
                Object w = unsafe.allocateInstance(world), data = unsafe.allocateInstance(info);
                Object p = loader.loadClass(dimension == 0 ? "rh" : "wd").newInstance();
                field(world,"x").set(w,data); field(world,"t").set(w,p);
                for (long time=0;time<24000;time+=137) for (float rain : new float[]{0F,0.5F,1F}) {
                    field(info,"e").setLong(data,time);
                    field(world,"i").setFloat(w,rain); field(world,"j").setFloat(w,rain);
                    float angle=(Float)world.getMethod("b",float.class).invoke(w,0F);
                    int subtracted=(Integer)world.getMethod("a",float.class).invoke(w,0F);
                    daylight.add(dimension+","+time+","+rain+","+angle+","+subtracted);
                }
            }
            Files.write(Paths.get(args[2],"vanilla-daylight.csv"),daylight);
            Class<?> manager = loader.loadClass("xv"), octaves = loader.loadClass("ug");
            List<String> climate = new ArrayList<>(); climate.add("seed,x,z,temperature,humidity,sky_temperature,sky_rgb");
            for (long seed : new long[]{0,173,-1,42,Long.MAX_VALUE}) {
                Object m = unsafe.allocateInstance(manager);
                for (int i=0;i<3;i++) field(manager,new String[]{"e","f","g"}[i]).set(m,octaves.getConstructor(Random.class,int.class).newInstance(new Random(seed * new long[]{9871,39811,543321}[i]), i==2?2:4));
                for (int[] pos : new int[][]{{0,0},{15,16},{-17,-1},{1000,-2000},{30000000,-30000000}}) {
                    double sky = (Double)manager.getMethod("b",int.class,int.class).invoke(m,pos[0],pos[1]);
                    manager.getMethod("a",int.class,int.class,int.class,int.class).invoke(m,pos[0],pos[1],1,1);
                    double t=((double[])field(manager,"a").get(m))[0], h=((double[])field(manager,"b").get(m))[0];
                    Object biome = loader.loadClass("kd").getField("a").get(null);
                    int skyRgb = (Integer)loader.loadClass("kd").getMethod("a",float.class).invoke(biome,(float)sky);
                    climate.add(seed+","+pos[0]+","+pos[1]+","+t+","+h+","+sky+","+(skyRgb&0xffffff));
                }
            }
            Files.write(Paths.get(args[2],"vanilla-climate.csv"),climate);
            // Feed asymmetric light fields through the original RenderBlocks methods.
            Class<?> access = loader.loadClass("xp"), renderer = loader.loadClass("cv"), tess = loader.loadClass("nw");
            Object tessellator = field(tess,"a").get(null);
            Object stone = ((Object[])field(block,"m").get(null))[1];
            List<String> faces = new ArrayList<>(); faces.add("scenario,smooth,x,y,z,red");
            for (int scenario=0;scenario<4;scenario++) {
                final int test = scenario;
                Object proxy = java.lang.reflect.Proxy.newProxyInstance(loader,new Class<?>[]{access}, (object,method,a) -> {
                    if (method.getName().equals("a") && a.length==3 && method.getReturnType()==int.class) {
                        int x=(Integer)a[0], y=(Integer)a[1], z=(Integer)a[2];
                        return test==0 ? 0 : ((x*3+y*5+z*7+test*11)&3)==0 ? (test==3?20:1) : 0;
                    }
                    if (method.getReturnType()==float.class) {
                        int level=Math.floorMod((Integer)a[0]*3+(Integer)a[1]*5+(Integer)a[2]*7+test*11,16);
                        float dark=1F-level/15F; return (1F-dark)/(dark*3F+1F)*0.95F+0.05F;
                    }
                    if (method.getReturnType()==boolean.class) return false;
                    if (method.getReturnType()==int.class) return 0;
                    return null;
                });
                for (boolean smooth : new boolean[]{false,true}) {
                    Object r=renderer.getConstructor(access).newInstance(proxy);
                    field(renderer,"f").setBoolean(r,true);
                    // Constructor default is 1, the original AO sampling mode.
                    field(tess,"w").setBoolean(tessellator,false);
                    tess.getMethod("b").invoke(tessellator);
                    renderer.getMethod(smooth?"a":"b",block,int.class,int.class,int.class,float.class,float.class,float.class).invoke(r,stone,0,0,0,1F,1F,1F);
                    int[] raw=(int[])field(tess,"g").get(tessellator);
                    int count=field(tess,"h").getInt(tessellator);
                    for(int i=0;i<count;i++) {
                        int base=i*8;
                        faces.add(test+","+smooth+","+Float.intBitsToFloat(raw[base])+","+Float.intBitsToFloat(raw[base+1])+","+Float.intBitsToFloat(raw[base+2])+","+(raw[base+5]&255));
                    }
                }
            }
            Files.write(Paths.get(args[2],"vanilla-face-lighting.csv"),faces);
            System.out.println("Wrote original-client light properties, brightness, climate, and face-lighting traces.");
        }
    }
}
