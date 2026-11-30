// Execute hash-checked original TextureCompassFX/TextureWatchFX at target zero.
// Seeded spring states exercise both the needle rasterizer and rotating dial.
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.lang.reflect.*;
import sun.misc.Unsafe;
public final class TraceVanillaInstruments {
 public static void main(String[] args)throws Exception {
  StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
  if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Expected original Beta client");
  String owner="";for(String line:Files.readAllLines(Paths.get(args[2]))) {
   String[] p=line.split("\t",-1);
   if(p[0].equals("c")){owner=p[2].replace('/','.');BakeVanillaBlockModels.classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
   else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))BakeVanillaBlockModels.members.put(owner+"/"+p[3],p[4]);
  }
  List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());
  try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
  Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);Unsafe unsafe=(Unsafe)f.get(null);
  try(URLClassLoader loader=new URLClassLoader(urls.toArray(new URL[0]))) {
   BakeVanillaBlockModels.loader=loader;
   Object mc=unsafe.allocateInstance(BakeVanillaBlockModels.cls("MinecraftImpl"));
   BakeVanillaBlockModels.get(BakeVanillaBlockModels.cls("Block"),"blocksList");
   List<String> samples=new ArrayList<>();
   for(int kind=0;kind<2;kind++)for(int sample=0;sample<8;sample++) {
    Object fx=BakeVanillaBlockModels.cls(kind==0?"TextureCompassFX":"TextureWatchFX").getConstructor(BakeVanillaBlockModels.cls("Minecraft")).newInstance(mc);
    double angle=(sample-4)*0.75,velocity=(sample-4)*0.03;
    BakeVanillaBlockModels.field(fx.getClass(),kind==0?"field_4229_i":"field_4222_j").setDouble(fx,angle);
    BakeVanillaBlockModels.field(fx.getClass(),kind==0?"field_4228_j":"field_4221_k").setDouble(fx,velocity);
    BakeVanillaBlockModels.call(fx,"onTick");
    List<Integer> pixels=new ArrayList<>();for(byte b:(byte[])BakeVanillaBlockModels.get(fx,"imageData"))pixels.add(b&255);
    samples.add("{\"kind\":"+kind+",\"angle\":"+angle+",\"velocity\":"+velocity+",\"pixels\":"+BakeVanillaBlockModels.json(pixels)+"}");
   }
   Files.writeString(Paths.get(args[3]),"{\"client_sha1\":\""+hash+"\",\"samples\":["+String.join(",",samples)+"]}\n");
  }
 }
}
