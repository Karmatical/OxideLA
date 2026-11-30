import java.nio.file.*;import java.security.*;
public class TraceVanillaBlockParticleProperties {
 public static void main(String[] a)throws Exception{
  StringBuilder h=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(a[0]))))h.append(String.format("%02x",b&255));
  if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  Class<?> c=Class.forName("uu");Object[] blocks=(Object[])c.getField("m").get(null);StringBuilder out=new StringBuilder("[");
  for(int i=0;i<256;i++){if(i>0)out.append(",");out.append(blocks[i]==null?"0.0":c.getField("bz").get(blocks[i]).toString());}out.append("]\n");Files.write(Paths.get(a[1]),out.toString().getBytes("UTF-8"));
 }
}
