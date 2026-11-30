// Original ModelRenderer/TexturedQuad oracle; no GL calls or game assets exported.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;

public final class TraceVanillaModels {
    static Field field(Class<?> type, String name) throws Exception {
        Field f=type.getDeclaredField(name); f.setAccessible(true); return f;
    }
    static String vector(float[] values) { return Arrays.toString(values); }
    static double[] rotate(double x,double y,double z,float[] angles,float[] pivot) {
        // ModelRenderer.render: translation * Rz * Ry * Rx (rightmost first).
        double s=Math.sin(angles[0]), c=Math.cos(angles[0]);
        double yy=y*c-z*s, zz=y*s+z*c; y=yy; z=zz;
        s=Math.sin(angles[1]); c=Math.cos(angles[1]);
        double xx=x*c+z*s; zz=-x*s+z*c; x=xx; z=zz;
        s=Math.sin(angles[2]); c=Math.cos(angles[2]);
        xx=x*c-y*s; yy=x*s+y*c;
        return new double[]{xx+pivot[0],yy+pivot[1],z+pivot[2]};
    }
    public static void main(String[] args) throws Exception {
        byte[] digest=java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])));
        StringBuilder hash=new StringBuilder(); for(byte b:digest) hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected vanilla b1.7.3");
        List<URL> urls=new ArrayList<>(); urls.add(Paths.get(args[0]).toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {
            files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});
        }
        try(URLClassLoader loader=new URLClassLoader(urls.toArray(new URL[0]))) {
            Class<?> model=loader.loadClass("ps"), quad=loader.loadClass("tz"), vertex=loader.loadClass("ib"), vec=loader.loadClass("bt");
            Method add=model.getMethod("a",float.class,float.class,float.class,int.class,int.class,int.class,float.class);
            int[][] shapes={{8,8,8,0,0},{8,8,6,0,0},{12,18,10,18,4},{4,12,4,40,16},{2,12,2,40,16},{8,16,6,28,8},{4,2,2,14,0},{3,5,7,10,3}};
            float[][] poses={{0F,0F,0F},{0.31F,-0.47F,0.23F},{(float)Math.PI/2F,0.35F,-0.19F}};
            float[] min={-3.25F,-5.5F,-2.125F}, pivot={1.25F,4F,-2.5F};
            List<String> records=new ArrayList<>();
            for(int[] shape:shapes) for(boolean mirror:new boolean[]{false,true}) for(float inflate:new float[]{0F,0.5F,1.75F}) for(float[] pose:poses) {
                Object m=model.getConstructor(int.class,int.class).newInstance(shape[3],shape[4]);
                field(model,"g").setBoolean(m,mirror);
                add.invoke(m,min[0],min[1],min[2],shape[0],shape[1],shape[2],inflate);
                StringBuilder json=new StringBuilder("{\"min\":"+vector(min)+",\"size\":["+shape[0]+","+shape[1]+","+shape[2]+"],\"texture\":["+shape[3]+","+shape[4]+"],\"mirror\":"+mirror+",\"inflation\":"+inflate+",\"pivot\":"+vector(pivot)+",\"angles\":"+vector(pose)+",\"faces\":[");
                Object[] faces=(Object[])field(model,"k").get(m);
                for(int i=0;i<faces.length;i++) {
                    if(i>0) json.append(','); json.append('[');
                    Object[] vertices=(Object[])field(quad,"a").get(faces[i]);
                    for(int j=0;j<vertices.length;j++) {
                        if(j>0) json.append(','); Object v=vertices[j], point=field(vertex,"a").get(v);
                        double x=field(vec,"a").getDouble(point), y=field(vec,"b").getDouble(point), z=field(vec,"c").getDouble(point);
                        float u=field(vertex,"b").getFloat(v), t=field(vertex,"c").getFloat(v);
                        double[] rotated=rotate(x,y,z,pose,pivot);
                        json.append('[').append(x).append(',').append(y).append(',').append(z).append(',').append(u).append(',').append(t).append(',').append(rotated[0]).append(',').append(rotated[1]).append(',').append(rotated[2]).append(']');
                    }
                    json.append(']');
                }
                records.add(json.append("]}").toString());
            }
            Class<?> access=loader.loadClass("xp"), renderer=loader.loadClass("cv"), block=loader.loadClass("uu"), tess=loader.loadClass("nw");
            Object proxy=java.lang.reflect.Proxy.newProxyInstance(loader,new Class<?>[]{access},(object,method,a)->{
                if(method.getReturnType()==float.class) return 1F;
                if(method.getReturnType()==boolean.class) return false;
                if(method.getReturnType()==int.class) return 0;
                return null;
            });
            Object render=renderer.getConstructor(access).newInstance(proxy);
            field(renderer,"f").setBoolean(render,true);
            Object t=field(tess,"a").get(null);
            field(tess,"w").setBoolean(t,false); tess.getMethod("b").invoke(t);
            Object stone=((Object[])field(block,"m").get(null))[1];
            renderer.getMethod("b",block,int.class,int.class,int.class,float.class,float.class,float.class).invoke(render,stone,0,0,0,1F,1F,1F);
            int[] raw=(int[])field(tess,"g").get(t); int count=field(tess,"h").getInt(t);
            List<String> blockVertices=new ArrayList<>();
            for(int i=0;i<count;i++) {
                int base=i*8;
                blockVertices.add("["+(i/6)+","+Float.intBitsToFloat(raw[base])+","+Float.intBitsToFloat(raw[base+1])+","+Float.intBitsToFloat(raw[base+2])+","+((Float.intBitsToFloat(raw[base+3])*256F-16F)/16F)+","+(Float.intBitsToFloat(raw[base+4])*16F)+"]");
            }
            Files.write(Paths.get(args[2]),("{\"client_sha1\":\""+hash+"\",\"cases\":[\n"+String.join(",\n",records)+"\n],\"block_vertices\":["+String.join(",",blockVertices)+"]}\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Wrote "+records.size()+" original cuboids / "+records.size()*24+" vertex/UV records.");
        }
    }
}
