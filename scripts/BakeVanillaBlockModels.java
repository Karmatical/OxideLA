// Bake numeric block meshes from the user's SHA-1 checked Beta client.
// No OpenGL context, game code or textures are exported. Tiny mappings come from RetroMCP.
import java.lang.reflect.*;
import java.net.*;
import java.nio.*;
import java.nio.file.*;
import java.util.*;

public final class BakeVanillaBlockModels {
    static final Map<String,String> classes = new HashMap<>(), members = new HashMap<>();
    static ClassLoader loader;
    static Class<?> cls(String name) throws Exception { return loader.loadClass(classes.get(name)); }
    static Field field(Class<?> type, String name) throws Exception {
        for (Class<?> c=type; c!=null; c=c.getSuperclass()) {
            try { Field f=c.getDeclaredField(members.getOrDefault(c.getName()+"/"+name,name)); f.setAccessible(true); return f; }
            catch (NoSuchFieldException e) { }
        }
        throw new NoSuchFieldException(type+"/"+name);
    }
    static Object get(Object o,String name) throws Exception { return field(o instanceof Class?(Class<?>)o:o.getClass(),name).get(o instanceof Class?null:o); }
    static Object call(Object o,String name,Object...args) throws Exception {
        for(Class<?> c=o instanceof Class?(Class<?>)o:o.getClass(); c!=null; c=c.getSuperclass()) {
            String mapped=members.getOrDefault(c.getName()+"/"+name,name);
            for(Method m:c.getDeclaredMethods()) if(m.getName().equals(mapped)&&m.getParameterCount()==args.length) {
                try {m.setAccessible(true);return m.invoke(o instanceof Class?null:o,args);} catch(IllegalArgumentException e) { }
            }
        }
        throw new NoSuchMethodException(name);
    }
    static String json(Object o) {
        if(o instanceof String) return "\""+o+"\"";
        if(o instanceof Iterable) {List<String> a=new ArrayList<>();for(Object v:(Iterable<?>)o)a.add(json(v));return "["+String.join(",",a)+"]";}
        if(o.getClass().isArray()) {List<Object>a=new ArrayList<>();for(int i=0;i<Array.getLength(o);i++)a.add(Array.get(o,i));return json(a);}
        return o.toString();
    }
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Expected original Beta 1.7.3 client");
        String owner="";
        for(String line:Files.readAllLines(Paths.get(args[2]))) {
            String[] p=line.split("\t",-1);
            if(p[0].equals("c")) {owner=p[2].replace('/','.');classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
            else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))members.put(owner+"/"+p[3],p[4]);
        }
        List<URL> urls=new ArrayList<>();urls.add(Paths.get(args[0]).toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {
            files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});
        }
        try(URLClassLoader l=new URLClassLoader(urls.toArray(new URL[0]))) {
            loader=l;
            Object[] blocks=(Object[])get(cls("Block"),"blocksList");
            Class<?> access=cls("IBlockAccess");
            final int[] state={0,0,0}; // block, metadata, neighbourhood variant
            Object proxy=java.lang.reflect.Proxy.newProxyInstance(l,new Class<?>[]{access},(o,m,a)->{
                if(m.getReturnType()==float.class)return 1F;
                String name=m.getName();
                for(Map.Entry<String,String> e:members.entrySet())if(e.getKey().startsWith(access.getName()+"/")&&e.getValue().equals(name)){name=e.getKey().substring(access.getName().length()+1);break;}
                int x=a!=null&&a.length>=3?(int)a[0]:0,y=a!=null&&a.length>=3?(int)a[1]:0,z=a!=null&&a.length>=3?(int)a[2]:0;
                if(state[0]==51)x-=state[1]&3;
                int id=x==0&&y==0&&z==0?state[0]:0;
                if(state[0]==85&&y==0) {
                    int bit=x==-1&&z==0?1:x==1&&z==0?2:z==-1&&x==0?4:z==1&&x==0?8:0;
                    if((state[2]&bit)!=0)id=85;
                }
                int side=x==-1&&z==0?0:x==1&&z==0?1:z==-1&&x==0?2:z==1&&x==0?3:-1;
                if(state[0]==55&&side>=0) {
                    int connection=(state[2]>>(side*2))&3;
                    if(connection==1&&y==0 || connection==2&&y==1 || connection==3&&y==-1)id=55;
                    if(connection==2&&y==0)id=1;
                }
                if(state[0]==51) {
                    int bit=side>=0&&y==0?side:x==0&&z==0&&y==-1?4:x==0&&z==0&&y==1?5:-1;
                    if(bit>=0&&(state[2]&(1<<bit))!=0)id=5;
                }
                if(state[0]==90&&y==0&&z==0&&Math.abs(x)==1&&state[2]==1)id=90;
                if(name.equals("getBlockId"))return id;
                if(name.equals("getBlockMetadata"))return state[1];
                if(name.equals("getBlockMaterial"))return get(blocks[id==0?1:id],"blockMaterial");
                if(name.equals("isBlockOpaqueCube"))return id!=0&&(boolean)call(blocks[id],"isOpaqueCube");
                if(name.equals("isBlockNormalCube"))return id!=0&&(boolean)call(get(blocks[id],"blockMaterial"),"getIsSolid")&&(boolean)call(blocks[id],"renderAsNormalBlock");
                if(m.getReturnType()==float.class)return 1F;
                if(m.getReturnType()==boolean.class)return false;
                if(m.getReturnType()==int.class)return 0;
                return null;
            });
            Object tess=get(cls("Tessellator"),"instance");
            // Retain quads; the client normally triangulates them in its buffer.
            field(cls("Tessellator"),"convertQuadsToTriangles").setBoolean(null,false);
            List<String> shapes=new ArrayList<>(), entries=new ArrayList<>();
            Map<String,Integer> dedup=new LinkedHashMap<>();
            boolean pistonHeads=args.length>4&&args[4].equals("piston-heads");
            int[] ids=pistonHeads?new int[]{34}:new int[]{26,27,28,29,30,33,34,50,51,53,55,59,64,65,66,67,69,70,71,72,75,76,77,81,85,90,92,93,94,96};
            for(int id:ids)for(int meta=0;meta<16;meta++)for(int mask=0;mask<(pistonHeads?2:id==85?16:id==55?256:id==51?64:id==90?2:1);mask++) {
                state[0]=id;state[1]=meta;state[2]=mask;
                Object renderer=cls("RenderBlocks").getConstructor(access).newInstance(proxy);
                field(cls("RenderBlocks"),"renderAllFaces").setBoolean(renderer,id==90);
                field(cls("Tessellator"),"isDrawing").setBoolean(tess,false);
                call(tess,"startDrawingQuads");
                int renderX=id==51?meta&3:0;
                if(pistonHeads)call(renderer,"func_31079_a",blocks[id],0,0,0,mask==1);
                else call(renderer,"renderBlockByRenderType",blocks[id],renderX,0,0);
                int[] raw=(int[])get(tess,"rawBuffer");int count=(int)get(tess,"vertexCount");
                List<Object> quads=new ArrayList<>();
                for(int i=0;i<count;i+=4) {
                    List<Object> q=new ArrayList<>();
                    for(int v=0;v<4;v++) {
                        int b=(i+v)*8;
                        int rgba=ByteOrder.nativeOrder()==ByteOrder.LITTLE_ENDIAN?raw[b+5]:Integer.reverseBytes(raw[b+5]);
                        q.add(new Object[]{Float.intBitsToFloat(raw[b])-renderX,Float.intBitsToFloat(raw[b+1]),Float.intBitsToFloat(raw[b+2]),Float.intBitsToFloat(raw[b+3]),Float.intBitsToFloat(raw[b+4]),rgba});
                    }
                    quads.add(q);
                }
                String shape=json(quads);
                Integer index=dedup.get(shape);
                if(index==null){index=shapes.size();dedup.put(shape,index);shapes.add(shape);}
                entries.add(json(new int[]{id,meta,mask,index}));
            }
            List<String> properties=new ArrayList<>();
            int[] burn=(int[])get(get(cls("Block"),"fire"),"chanceToEncourageFire");
            for(int id=1;id<blocks.length;id++)if(blocks[id]!=null)properties.add(json(new Object[]{id,call(blocks[id],"getRenderType"),call(blocks[id],"renderAsNormalBlock"),call(blocks[id],"canProvidePower"),burn[id]>0}));
            String result="{\"client_sha1\":\""+hash+"\",\"vertex_format\":\"x,y,z,atlas_u,atlas_v,rgba_le_i32\",\"little_endian\":true,\"properties\":["+String.join(",",properties)+"],\"entries\":[\n"+String.join(",\n",entries)+"\n],\"shapes\":[\n"+String.join(",\n",shapes)+"\n]}\n";
            Files.write(Paths.get(args[3]),result.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Baked "+entries.size()+" states into "+shapes.size()+" distinct numeric meshes.");
        }
    }
}
