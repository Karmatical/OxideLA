// Original death ticks and RenderLiving/RenderSpider corpse rotation; no GL context.
import java.lang.reflect.*;import java.net.*;import java.nio.file.*;import java.security.*;import java.util.*;import sun.misc.Unsafe;
public class TraceVanillaDeath {
 static int particles;
 public static class World extends fd {
  public World(){super((fd)null,(xa)null);}
  @Override public void a(String kind,double x,double y,double z,double vx,double vy,double vz){if(kind.equals("explode"))particles++;}
 }
 public static class Probe extends ls {
  public Probe(){super((fd)null);}
  @Override public boolean k_(){return false;}
  @Override public boolean ah(){return false;}
  @Override public boolean W(){return false;}
 }
 public static void main(String[] args)throws Exception{
  StringBuilder hash=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
  if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  Field uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);Unsafe u=(Unsafe)uf.get(null);
  TraceVanillaCombatCamera.unsafe=u;TraceVanillaCombatCamera.mappings(Paths.get(args[2]));
  java.io.PrintStream out=System.out;System.setOut(System.err);Class.forName("uu");System.setOut(out);
  Probe p=(Probe)u.allocateInstance(Probe.class);World w=(World)u.allocateInstance(World.class);w.B=true;p.aI=w;
  Field random=sn.class.getDeclaredField("bs");random.setAccessible(true);random.set(p,new Random(173));p.Y=0;p.aa=10;p.bg=0.6F;p.bh=1.8F;
  List<String> ticks=new ArrayList<>();ticks.add("tick,hurt,death,removed,particles");
  for(int tick=1;tick<=21;tick++){p.U();ticks.add(tick+","+p.aa+","+p.ad+","+p.be+","+particles);}
  Files.write(Paths.get(args[3]),(String.join("\n",ticks)+"\n").getBytes("UTF-8"));
  List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))){files.filter(f->f.toString().endsWith(".jar")).forEach(f->{try{urls.add(f.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
  List<String> rows=new ArrayList<>();rows.add("spider,tick,partial,degrees");
  try(TraceVanillaCombatCamera.OracleLoader loader=new TraceVanillaCombatCamera.OracleLoader(urls.toArray(new URL[0]),Paths.get(args[0])) { @Override public Class<?> loadClass(String name)throws ClassNotFoundException {if(TraceVanillaCombatCamera.classes.containsValue(name)){Class<?> c=findLoadedClass(name);return c==null?findClass(name):c;}return super.loadClass(name);} }){
   Object entity;
   for(boolean spider:new boolean[]{false,true}){entity=TraceVanillaCombatCamera.allocate(loader,spider?"EntitySpider":"EntityPig");Object renderer=TraceVanillaCombatCamera.allocate(loader,spider?"RenderSpider":"RenderLiving");Method rotate=TraceVanillaCombatCamera.method(loader.loadClass(TraceVanillaCombatCamera.cls("RenderLiving")),"RenderLiving","rotateCorpse",loader.loadClass(TraceVanillaCombatCamera.cls("EntityLiving")),float.class,float.class,float.class);
    for(int tick=0;tick<=20;tick++)for(float partial:new float[]{0F,0.25F,0.5F,0.75F,1F}){TraceVanillaCombatCamera.set(entity,"EntityLiving","deathTime",tick);TraceVanillaCombatCamera.Capture.reset();rotate.invoke(renderer,entity,0F,180F,partial);rows.add(spider+","+tick+","+partial+","+TraceVanillaCombatCamera.Capture.roll);}
   }
  }
  Files.write(Paths.get(args[4]),(String.join("\n",rows)+"\n").getBytes("UTF-8"));
 }
}
