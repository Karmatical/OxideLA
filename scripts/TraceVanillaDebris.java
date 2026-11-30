// Original EntityFX debris gravity and drag, with an isolated flat-floor mover.
import java.lang.reflect.*;import java.nio.file.*;import java.security.*;import java.util.*;import sun.misc.Unsafe;
public class TraceVanillaDebris {
 static boolean floor;
 public static class Probe extends qm {
  public Probe(){super((fd)null,0,0,0,0,0,0,uu.m[1],0,0);}
  void init(){h=1F;f=100;e=0;}
  @Override public void b(double x,double y,double z){
   double half=(double)0.2F/2;aX=floor&&y<0&&aN-half+y<=1;
   if(aX){y=1+half-aN;aQ=0;}aM+=x;aN+=y;aO+=z;
  }
 }
 public static void main(String[] a)throws Exception{
  StringBuilder h=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(a[0]))))h.append(String.format("%02x",b&255));if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);Unsafe u=(Unsafe)f.get(null);List<String> rows=new ArrayList<>();rows.add("scenario,tick,x,y,z,vx,vy,vz");
  for(String scenario:new String[]{"air","floor"}){floor=scenario.equals("floor");Probe p=(Probe)u.allocateInstance(Probe.class);p.init();p.aM=8.5;p.aN=3;p.aO=8.5;p.aP=0.1;p.aQ=0.2;p.aR=-0.1;
   for(int tick=1;tick<=25;tick++){p.w_();rows.add(scenario+","+tick+","+p.aM+","+p.aN+","+p.aO+","+p.aP+","+p.aQ+","+p.aR);}
  }Files.write(Paths.get(a[1]),(String.join("\n",rows)+"\n").getBytes("UTF-8"));
 }
}
