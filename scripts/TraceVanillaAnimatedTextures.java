// Numeric original TextureFX oracle. Flame bottom-row randomness cannot reach
// the visible 16x16 portion during the one-step seeded-state comparisons.
import java.net.*;
import java.nio.file.*;
import java.util.*;
public final class TraceVanillaAnimatedTextures {
    static List<Integer> bytes(byte[] data) {List<Integer> result=new ArrayList<>();for(byte b:data)result.add(b&255);return result;}
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Expected vanilla client");
        String owner="";for(String line:Files.readAllLines(Paths.get(args[2]))) {
            String[] p=line.split("\t",-1);
            if(p[0].equals("c")){owner=p[2].replace('/','.');BakeVanillaBlockModels.classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
            else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))BakeVanillaBlockModels.members.put(owner+"/"+p[3],p[4]);
        }
        List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
        try(URLClassLoader loader=new URLClassLoader(urls.toArray(new URL[0]))) {
            BakeVanillaBlockModels.loader=loader;
            Object portal=BakeVanillaBlockModels.cls("TexturePortalFX").newInstance();List<Object> frames=new ArrayList<>();
            for(byte[] frame:(byte[][])BakeVanillaBlockModels.get(portal,"portalTextureData"))frames.add(bytes(frame));
            List<String> flames=new ArrayList<>();
            for(int sample=0;sample<8;sample++) {
                Object flame=BakeVanillaBlockModels.cls("TextureFlamesFX").getConstructor(int.class).newInstance(sample&1);
                float[] cells=(float[])BakeVanillaBlockModels.get(flame,"field_1133_g");List<Object> initial=new ArrayList<>();
                for(int i=0;i<cells.length;i++){cells[i]=sample<3?sample*0.3F:((i*17+sample*31)%101)/100F;initial.add(cells[i]);}
                BakeVanillaBlockModels.call(flame,"onTick");
                flames.add("{\"initial\":"+BakeVanillaBlockModels.json(initial)+",\"pixels\":"+BakeVanillaBlockModels.json(bytes((byte[])BakeVanillaBlockModels.get(flame,"imageData")))+"}");
            }
            Files.write(Paths.get(args[3]),("{\"client_sha1\":\""+hash+"\",\"portal\":"+BakeVanillaBlockModels.json(frames)+",\"fire\":["+String.join(",",flames)+"]}\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Traced 32 portal frames and 8 seeded flame states.");
        }
    }
}
