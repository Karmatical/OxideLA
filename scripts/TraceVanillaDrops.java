// Execute original item/falling-sand tick bytecode. A controlled movement adapter
// supplies a flat floor; world/environment side effects are excluded from this oracle.
import java.lang.reflect.*;
import java.nio.file.*;
import java.security.*;
import sun.misc.Unsafe;
public class TraceVanillaDrops {
 static boolean floor; static int ground;
 public static class World extends fd {
  public World(){super((fd)null,(xa)null);}
  @Override public int a(int x,int y,int z){return y==0?ground:0;}
  @Override public ln f(int x,int y,int z){return ln.a;}
  @Override public boolean a(int id,int x,int y,int z,boolean b,int face){return false;}
 }
 static void move(sn p,double x,double y,double z){
  double half=p instanceof Sand? (double)0.98F/2:0.125;
  p.aX=floor && y<0 && p.aN-half+y<=1;
  if(p.aX){y=1+half-p.aN;p.aQ=0;}
  p.aM+=x;p.aN+=y;p.aO+=z;
  p.aW.b=p.aN-half;p.aW.e=p.aN+half;
 }
 public static class Item extends hl {
  public Item(){super((fd)null);}
  @Override public void U(){} // Entity base environmental effects are outside this trace.
  @Override protected boolean c(double x,double y,double z){return false;}
  @Override public void b(double x,double y,double z){move(this,x,y,z);}
 }
 public static class Sand extends ju {
  public Sand(){super((fd)null);}
  @Override public void b(double x,double y,double z){move(this,x,y,z);}
 }
 public static void main(String[] args)throws Exception {
  byte[] hash=MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
  StringBuilder h=new StringBuilder();for(byte b:hash)h.append(String.format("%02x",b&255));
  if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);Unsafe u=(Unsafe)f.get(null);
  java.io.PrintStream out=System.out;System.setOut(System.err);Class.forName("uu");System.setOut(out);
  System.out.println("scenario,tick,x,y,z,vx,vy,vz");
  for(String scenario:new String[]{"item_air","item_stone","item_ice","sand_air","sand_floor"}){
   boolean sand=scenario.startsWith("sand"); floor=scenario.endsWith("stone")||scenario.endsWith("ice")||scenario.endsWith("floor");ground=scenario.endsWith("ice")?79:1;
   sn p=(sn)u.allocateInstance(sand?Sand.class:Item.class);World w=(World)u.allocateInstance(World.class);w.B=true;p.aI=w;
   if(sand)((ju)p).a=12;
   p.aM=8.5;p.aN=3;p.aO=8.5;p.aP=0.125;p.aQ=0.2F;p.aR=-0.0625;
   u.putObject(p,u.objectFieldOffset(sn.class.getField("aW")),u.allocateInstance(eq.class));
   p.aW.b=p.aN-(sand?(double)0.98F/2:0.125);p.aW.e=p.aN+(sand?(double)0.98F/2:0.125);
   for(int tick=1;tick<=25;tick++) {p.w_();System.out.println(scenario+","+tick+","+p.aM+","+p.aN+","+p.aO+","+p.aP+","+p.aQ+","+p.aR);if(sand&&p.aX)break;}
  }
 }
}
