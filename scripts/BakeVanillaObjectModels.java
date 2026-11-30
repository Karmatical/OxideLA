// Original model constructors and TexturedQuad values; no GL, textures or game code exported.
// Compile alongside BakeVanillaBlockModels and TraceVanillaModels.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;

public final class BakeVanillaObjectModels {
    static List<Object> mesh(Object part) throws Exception {
        float[] angles={((Number)BakeVanillaBlockModels.get(part,"rotateAngleX")).floatValue(),((Number)BakeVanillaBlockModels.get(part,"rotateAngleY")).floatValue(),((Number)BakeVanillaBlockModels.get(part,"rotateAngleZ")).floatValue()};
        float[] pivot={((Number)BakeVanillaBlockModels.get(part,"rotationPointX")).floatValue(),((Number)BakeVanillaBlockModels.get(part,"rotationPointY")).floatValue(),((Number)BakeVanillaBlockModels.get(part,"rotationPointZ")).floatValue()};
        List<Object> quads=new ArrayList<>();
        // These names are the original SHA-1 checked ModelRenderer/TexturedQuad fields.
        for(Object q:(Object[])TraceVanillaModels.field(part.getClass(),"k").get(part)) {
            List<Object> vertices=new ArrayList<>();
            for(Object v:(Object[])TraceVanillaModels.field(q.getClass(),"a").get(q)) {
                Object p=TraceVanillaModels.field(v.getClass(),"a").get(v);
                double x=TraceVanillaModels.field(p.getClass(),"a").getDouble(p), y=TraceVanillaModels.field(p.getClass(),"b").getDouble(p), z=TraceVanillaModels.field(p.getClass(),"c").getDouble(p);
                double[] r=TraceVanillaModels.rotate(x,y,z,angles,pivot);
                float u=TraceVanillaModels.field(v.getClass(),"b").getFloat(v), t=TraceVanillaModels.field(v.getClass(),"c").getFloat(v);
                // Model UVs are 64x32; the runtime skin array pads to 64x64.
                vertices.add(new Object[]{r[0],r[1],r[2],u,t/2F});
            }
            quads.add(vertices);
        }
        return quads;
    }
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Expected original Beta 1.7.3 client");
        String owner="";
        for(String line:Files.readAllLines(Paths.get(args[2]))) {
            String[] p=line.split("\t",-1);
            if(p[0].equals("c")) {owner=p[2].replace('/','.');BakeVanillaBlockModels.classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
            else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))BakeVanillaBlockModels.members.put(owner+"/"+p[3],p[4]);
        }
        List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {
            files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});
        }
        try(URLClassLoader loader=new URLClassLoader(urls.toArray(new URL[0]))) {
            BakeVanillaBlockModels.loader=loader;
            List<String> models=new ArrayList<>();
            for(String[] spec:new String[][]{{"boat","ModelBoat","boatSides"},{"cart","ModelMinecart","sideModels"}}) {
                Object model=BakeVanillaBlockModels.cls(spec[1]).newInstance();
                Object[] parts=(Object[])BakeVanillaBlockModels.get(model,spec[2]);
                List<Object> quads=new ArrayList<>();
                if(spec[0].equals("cart"))BakeVanillaBlockModels.field(parts[5].getClass(),"rotationPointY").setFloat(parts[5],4.1F);
                for(Object part:parts)if(part!=null)quads.addAll(mesh(part));
                models.add("\""+spec[0]+"\":"+BakeVanillaBlockModels.json(quads));
            }
            Object sign=BakeVanillaBlockModels.cls("SignModel").newInstance();
            for(String name:new String[]{"signBoard","signStick"})models.add("\""+name+"\":"+BakeVanillaBlockModels.json(mesh(BakeVanillaBlockModels.get(sign,name))));
            List<Object> art=new ArrayList<>();
            for(Object entry:BakeVanillaBlockModels.cls("EnumArt").getEnumConstants())art.add(new Object[]{BakeVanillaBlockModels.get(entry,"title"),BakeVanillaBlockModels.get(entry,"sizeX"),BakeVanillaBlockModels.get(entry,"sizeY"),BakeVanillaBlockModels.get(entry,"offsetX"),BakeVanillaBlockModels.get(entry,"offsetY")});
            Files.write(Paths.get(args[3]),("{\"client_sha1\":\""+hash+"\",\"models\":{"+String.join(",\n",models)+"},\"art\":"+BakeVanillaBlockModels.json(art)+"}\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Baked boat, cart, sign board/stick and "+art.size()+" painting layouts.");
        }
    }
}
