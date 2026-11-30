// Original TileEntityPiston progress and offsets, with an empty entity query.
import java.lang.reflect.*;
import java.nio.file.*;
import java.security.*;
import java.util.*;
import sun.misc.Unsafe;
public class TraceVanillaPistons {
 public static class World extends fd {
  public World(){super((fd)null,(xa)null);}
  @Override public List b(sn entity,eq box){return Collections.emptyList();}
 }
 public static void main(String[] args)throws Exception{
  byte[] hash=MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
  StringBuilder h=new StringBuilder();for(byte b:hash)h.append(String.format("%02x",b&255));
  if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);Unsafe u=(Unsafe)f.get(null);
  java.io.PrintStream out=System.out;System.setOut(System.err);Class.forName("uu");System.setOut(out);
  System.out.println("facing,extending,tick,partial,progress,x,y,z");
  for(int face=0;face<6;face++)for(boolean extending:new boolean[]{true,false}){
   uk p=new uk(1,0,face,extending,false);p.d=(World)u.allocateInstance(World.class);
   for(int tick=0;tick<=2;tick++){
    if(tick>0)p.n_();
    for(float partial:new float[]{0F,0.25F,0.5F,0.75F,1F})System.out.println(face+","+extending+","+tick+","+partial+","+p.a(partial)+","+p.b(partial)+","+p.c(partial)+","+p.d(partial));
   }
  }
 }
}
