// Numeric flags for RenderPlayer/RenderBiped item transform selection.
import java.nio.file.*;import java.security.*;
public class TraceVanillaEquipment {
 public static void main(String[] args)throws Exception {
  StringBuilder h=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))h.append(String.format("%02x",b&255));
  if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
  java.io.PrintStream out=System.out;System.setOut(System.err);Class.forName("uu");
  Class<?> item=Class.forName("gm");Object[] items=(Object[])item.getField("c").get(null);StringBuilder s=new StringBuilder("[\n");boolean first=true;
  for(int id=0;id<items.length;id++)if(items[id]!=null){if(!first)s.append(",\n");first=false;s.append("["+id+","+item.getMethod("b").invoke(items[id])+","+item.getMethod("c").invoke(items[id])+"]");}
  s.append("\n]\n");Files.write(Paths.get(args[1]),s.toString().getBytes("UTF-8"));System.setOut(out);
 }
}
