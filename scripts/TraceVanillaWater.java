// Independent scene oracle: run original RenderBlocks with real neighbour IDs,
// metadata and face culling. Compile alongside BakeVanillaBlockModels.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
public final class TraceVanillaWater {
    static class Scene {
        String name; int[] origin; List<int[]> blocks=new ArrayList<>();
        Scene(String name,int id,int meta,int x,int y,int z) {this.name=name;origin=new int[]{x,y,z};add(id,meta,0,0,0);}
        Scene add(int id,int meta,int x,int y,int z) {blocks.add(new int[]{id,meta,x+origin[0],y+origin[1],z+origin[2]});return this;}
    }
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Expected vanilla Beta client");
        String owner="";for(String line:Files.readAllLines(Paths.get(args[2]))) {
            String[] p=line.split("\t",-1);
            if(p[0].equals("c")){owner=p[2].replace('/','.');BakeVanillaBlockModels.classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
            else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))BakeVanillaBlockModels.members.put(owner+"/"+p[3],p[4]);
        }
        List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
        List<Scene> scenes=new ArrayList<>();
        scenes.add(new Scene("isolated",8,0,-1,64,15));
        for(int direction=0;direction<9;direction++) {
            Scene scene=new Scene("flow-"+direction,8,2,-1,64,15);
            for(int x=-1;x<=1;x++)for(int z=-1;z<=1;z++)if(x!=0||z!=0) {
                int dx=direction%3-1,dz=direction/3-1;
                int level=Math.max(0,Math.min(7,2+x*dx+z*dz));
                scene.add(8,level,x,0,z);
            }
            scenes.add(scene);
        }
        try(URLClassLoader loader=new URLClassLoader(urls.toArray(new URL[0]))) {
            BakeVanillaBlockModels.loader=loader;Object[] blocks=(Object[])BakeVanillaBlockModels.get(BakeVanillaBlockModels.cls("Block"),"blocksList");
            Object tess=BakeVanillaBlockModels.get(BakeVanillaBlockModels.cls("Tessellator"),"instance");
            BakeVanillaBlockModels.field(tess.getClass(),"convertQuadsToTriangles").setBoolean(null,false);
            Class<?> access=BakeVanillaBlockModels.cls("IBlockAccess");List<String> records=new ArrayList<>();
            for(Scene scene:scenes) {
                Object proxy=java.lang.reflect.Proxy.newProxyInstance(loader,new Class<?>[]{access},(o,m,a)->{
                    if(m.getReturnType()==float.class)return 1F;
                    String name=m.getName();for(Map.Entry<String,String> e:BakeVanillaBlockModels.members.entrySet())if(e.getKey().startsWith(access.getName()+"/")&&e.getValue().equals(name)){name=e.getKey().substring(access.getName().length()+1);break;}
                    int[] b={0,0,0,0,0};for(int[] candidate:scene.blocks)if(a!=null&&a.length>=3&&candidate[2]==(int)a[0]&&candidate[3]==(int)a[1]&&candidate[4]==(int)a[2]){b=candidate;break;}
                    int id=b[0];if(name.equals("getBlockId"))return id;if(name.equals("getBlockMetadata"))return b[1];
                    if(name.equals("getBlockMaterial"))return id==0?BakeVanillaBlockModels.get(BakeVanillaBlockModels.cls("Material"),"air"):BakeVanillaBlockModels.get(blocks[id],"blockMaterial");
                    if(name.equals("isBlockOpaqueCube"))return id!=0&&(boolean)BakeVanillaBlockModels.call(blocks[id],"isOpaqueCube");
                    if(name.equals("isBlockNormalCube"))return id!=0&&(boolean)BakeVanillaBlockModels.call(BakeVanillaBlockModels.get(blocks[id],"blockMaterial"),"getIsSolid")&&(boolean)BakeVanillaBlockModels.call(blocks[id],"renderAsNormalBlock");
                    if(m.getReturnType()==float.class)return 1F;if(m.getReturnType()==boolean.class)return false;if(m.getReturnType()==int.class)return 0;return null;
                });
                Object renderer=BakeVanillaBlockModels.cls("RenderBlocks").getConstructor(access).newInstance(proxy);
                BakeVanillaBlockModels.field(tess.getClass(),"isDrawing").setBoolean(tess,false);BakeVanillaBlockModels.call(tess,"startDrawingQuads");
                BakeVanillaBlockModels.call(renderer,"renderBlockByRenderType",blocks[scene.blocks.get(0)[0]],scene.origin[0],scene.origin[1],scene.origin[2]);
                int[] raw=(int[])BakeVanillaBlockModels.get(tess,"rawBuffer");int count=(int)BakeVanillaBlockModels.get(tess,"vertexCount");List<Object> vertices=new ArrayList<>();
                for(int i=0;i<count;i++){int b=i*8;vertices.add(new Object[]{Float.intBitsToFloat(raw[b]),Float.intBitsToFloat(raw[b+1]),Float.intBitsToFloat(raw[b+2]),Float.intBitsToFloat(raw[b+3]),Float.intBitsToFloat(raw[b+4]),raw[b+5]});}
                records.add("{\"name\":\""+scene.name+"\",\"blocks\":"+BakeVanillaBlockModels.json(scene.blocks)+",\"vertices\":"+BakeVanillaBlockModels.json(vertices)+"}");
            }
            Files.write(Paths.get(args[3]),("{\"client_sha1\":\""+hash+"\",\"scenes\":[\n"+String.join(",\n",records)+"]}\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Traced "+records.size()+" original water scenes.");
        }
    }
}
