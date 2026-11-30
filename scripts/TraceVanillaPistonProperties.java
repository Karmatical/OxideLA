import java.nio.file.*;
import java.security.*;
public class TraceVanillaPistonProperties {
 public static void main(String[] args) throws Exception {
  byte[] hash=MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
  StringBuilder h=new StringBuilder(); for(byte b:hash) h.append(String.format("%02x",b&255));
  if(!h.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Wrong client jar");
  java.io.PrintStream out=System.out; System.setOut(System.err);
  Class<?> block=Class.forName("uu"); Object[] blocks=(Object[])block.getField("m").get(null);
  Class<?> container=Class.forName("rw");
  StringBuilder s=new StringBuilder("[\n");
  for(int i=0;i<256;i++) { Object b=blocks[i]; int mobility=b==null?2:((Number)block.getMethod("h").invoke(b)).intValue(); s.append("["+mobility+","+(b!=null&&container.isInstance(b))+"]"+(i==255?"\n":",\n")); }
  s.append("]\n"); Files.write(Paths.get(args[1]),s.toString().getBytes("UTF-8")); System.setOut(out);
 }
}
