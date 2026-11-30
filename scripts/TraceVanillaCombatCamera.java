// Executes original b1.7.3 model/camera/mouse bytecode without a window or world.
// GL transforms are captured; world rays are recorded and return no collision.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import sun.misc.Unsafe;

public class TraceVanillaCombatCamera {
    static final Map<String,String> classes = new HashMap<>(), fields = new HashMap<>(), methods = new HashMap<>();
    static Unsafe unsafe;
    static String cls(String name) { return classes.get(name); }
    static Field field(Class<?> type, String name) throws Exception {
        for(Class<?> c=type;c!=null;c=c.getSuperclass()) try {
            Field f=c.getDeclaredField(name); f.setAccessible(true); return f;
        } catch(NoSuchFieldException ignored) {}
        throw new NoSuchFieldException(type.getName()+"."+name);
    }
    static void set(Object o,String owner,String name,Object value) throws Exception { field(o.getClass(),fields.get(owner+"."+name)).set(o,value); }
    static Object get(Object o,String owner,String name) throws Exception { return field(o.getClass(),fields.get(owner+"."+name)).get(o); }
    static Method method(Class<?> type,String owner,String name,Class<?>... params) throws Exception {
        Method m=type.getDeclaredMethod(methods.get(owner+"."+name),params); m.setAccessible(true); return m;
    }
    static void mappings(Path path) throws Exception {
        String owner="";
        for(String line:Files.readAllLines(path)) {
            String[] c=line.split("\t",-1);
            if(c[0].equals("c")) { owner=c[1].substring(c[1].lastIndexOf('/')+1); classes.put(owner,c[2]); }
            else if(c.length>4 && c[1].equals("f")) fields.put(owner+"."+c[3],c[4]);
            else if(c.length>4 && c[1].equals("m")) methods.put(owner+"."+c[3],c[4]);
        }
    }
    public static class Capture {
        static double[] matrix;
        static float roll;
        static boolean water;
        static List<String> rays;
        static void reset() { roll=0F; matrix=new double[16]; for(int i=0;i<4;i++) matrix[i*5]=1.; rays=new ArrayList<>(); }
        static void multiply(double[] rhs) {
            double[] next=new double[16];
            for(int col=0;col<4;col++) for(int row=0;row<4;row++) for(int k=0;k<4;k++) next[col*4+row]+=matrix[k*4+row]*rhs[col*4+k];
            matrix=next;
        }
        public static void glTranslatef(float x,float y,float z) {
            double[] t=new double[16]; for(int i=0;i<4;i++) t[i*5]=1.; t[12]=x;t[13]=y;t[14]=z; multiply(t);
        }
        public static void glRotatef(float degrees,float x,float y,float z) {
            if(z==1F)roll=degrees;
            double angle=Math.toRadians(degrees),c=Math.cos(angle),s=Math.sin(angle),n=Math.sqrt(x*x+y*y+z*z);
            double a=x/n,b=y/n,d=z/n,t=1.-c;
            multiply(new double[]{t*a*a+c,t*a*b+s*d,t*a*d-s*b,0,t*a*b-s*d,t*b*b+c,t*b*d+s*a,0,t*a*d+s*b,t*b*d-s*a,t*d*d+c,0,0,0,0,1});
        }
        public static boolean inWater(Object entity,Object material) { return water; }
        public static Object ray(Object start,Object end) throws Exception {
            double[] coordinates=new double[6];
            for(int i=0;i<3;i++) {
                coordinates[i]=field(start.getClass(),new String[]{"a","b","c"}[i]).getDouble(start);
                coordinates[i+3]=field(end.getClass(),new String[]{"a","b","c"}[i]).getDouble(end);
            }
            rays.add(Arrays.toString(coordinates)); return null;
        }
    }
    static class OracleLoader extends URLClassLoader {
        final Path jar;
        OracleLoader(URL[] urls,Path jar) { super(urls,TraceVanillaCombatCamera.class.getClassLoader());this.jar=jar; }
        @Override protected Class<?> findClass(String name) throws ClassNotFoundException {
            try(JarFile file=new JarFile(jar.toFile())) {
                JarEntry entry=file.getJarEntry(name.replace('.','/')+".class");
                if(entry==null) return super.findClass(name);
                ClassNode c=new ClassNode(); new ClassReader(file.getInputStream(entry)).accept(c,0);
                if(name.replace('.','/').equals(cls("Minecraft"))) c.access &= ~Opcodes.ACC_ABSTRACT;
                for(MethodNode m:c.methods) {
                    if(name.equals(cls("EntityRenderer")) || name.equals(cls("RenderLiving")) || name.equals(cls("RenderPlayer"))) for(AbstractInsnNode node:m.instructions.toArray()) if(node instanceof MethodInsnNode) {
                        MethodInsnNode call=(MethodInsnNode)node;
                        if(call.owner.equals("org/lwjgl/opengl/GL11") && (call.name.equals("glRotatef") || call.name.equals("glTranslatef"))) call.owner="TraceVanillaCombatCamera$Capture";
                        if(call.desc.equals("(L"+cls("Material")+";)Z")) {
                            call.setOpcode(Opcodes.INVOKESTATIC);call.owner="TraceVanillaCombatCamera$Capture";call.name="inWater";call.desc="(Ljava/lang/Object;Ljava/lang/Object;)Z";call.itf=false;
                        }
                    }
                    if(name.equals(cls("World")) && m.name.equals(methods.get("World.rayTraceBlocks")) && m.desc.equals("(L"+cls("Vec3D")+";L"+cls("Vec3D")+";)L"+cls("MovingObjectPosition")+";")) {
                        m.instructions.clear();m.tryCatchBlocks.clear();m.localVariables=null;
                        m.instructions.add(new VarInsnNode(Opcodes.ALOAD,1));m.instructions.add(new VarInsnNode(Opcodes.ALOAD,2));
                        m.instructions.add(new MethodInsnNode(Opcodes.INVOKESTATIC,"TraceVanillaCombatCamera$Capture","ray","(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",false));
                        m.instructions.add(new TypeInsnNode(Opcodes.CHECKCAST,cls("MovingObjectPosition")));m.instructions.add(new InsnNode(Opcodes.ARETURN));
                    }
                    if(name.equals(cls("RenderGlobal")) && m.name.equals(methods.get("RenderGlobal.func_27307_a")) && m.desc.equals("(DDDF)Z")) {
                        m.instructions.clear();m.tryCatchBlocks.clear();m.localVariables=null;
                        m.instructions.add(new InsnNode(Opcodes.ICONST_0));m.instructions.add(new InsnNode(Opcodes.IRETURN));
                    }
                }
                ClassWriter writer=new ClassWriter(ClassWriter.COMPUTE_MAXS);c.accept(writer);byte[] bytes=writer.toByteArray();return defineClass(name,bytes,0,bytes.length);
            } catch(Exception e) { throw new ClassNotFoundException(name,e); }
        }
    }
    static Object allocate(ClassLoader loader,String name) throws Exception { return unsafe.allocateInstance(loader.loadClass(cls(name).replace('/','.'))); }
    public static void main(String[] args) throws Exception {
        Path jar=Paths.get(args[0]);
        byte[] digest=java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(jar));
        StringBuilder hash=new StringBuilder();for(byte b:digest) hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected original b1.7.3 client");
        mappings(Paths.get(args[2]));
        Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);unsafe=(Unsafe)u.get(null);
        List<URL> urls=new ArrayList<>();urls.add(jar.toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) { files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}}); }
        try(OracleLoader loader=new OracleLoader(urls.toArray(new URL[0]),jar)) {
            Class<?> model=loader.loadClass(cls("ModelBiped"));
            List<String> rows=new ArrayList<>();rows.add("progress,phase,amount,age,head,pitch,sneak,part,rx,ry,rz,px,py,pz");
            String[] parts={"bipedHead","bipedHeadwear","bipedBody","bipedRightArm","bipedRightLeg","bipedLeftArm","bipedLeftLeg"};
            for(float progress:new float[]{0F,0.0625F,0.125F,0.25F,0.5F,0.75F,0.9375F}) for(boolean sneak:new boolean[]{false,true}) for(int scenario=0;scenario<3;scenario++) {
                Object m=model.getConstructor().newInstance();set(m,"ModelBase","onGround",progress);set(m,"ModelBiped","isSneak",sneak);
                float phase=scenario==0?0F:3F,amount=scenario==0?0F:0.7F,age=8F,head=20F,pitch=new float[]{0F,-35F,45F}[scenario];
                method(model,"ModelBase","setRotationAngles",float.class,float.class,float.class,float.class,float.class,float.class).invoke(m,phase,amount,age,head,pitch,0.0625F);
                for(int part=0;part<parts.length;part++) {
                    Object bone=get(m,"ModelBiped",parts[part]);
                    rows.add(progress+","+phase+","+amount+","+age+","+head+","+pitch+","+sneak+","+part+","+get(bone,"ModelRenderer","rotateAngleX")+","+get(bone,"ModelRenderer","rotateAngleY")+","+get(bone,"ModelRenderer","rotateAngleZ")+","+get(bone,"ModelRenderer","rotationPointX")+","+get(bone,"ModelRenderer","rotationPointY")+","+get(bone,"ModelRenderer","rotationPointZ"));
                }
            }
            Files.write(Paths.get(args[3]),(String.join("\n",rows)+"\n").getBytes("UTF-8"));
            Object mc=allocate(loader,"Minecraft"),options=allocate(loader,"GameSettings"),renderer=allocate(loader,"EntityRenderer"),player=unsafe.allocateInstance(loader.loadClass("dc"));
            set(mc,"Minecraft","gameSettings",options);set(mc,"Minecraft","renderViewEntity",player);set(mc,"Minecraft","theWorld",allocate(loader,"World"));set(mc,"Minecraft","renderGlobal",allocate(loader,"RenderGlobal"));set(renderer,"EntityRenderer","mc",mc);
            set(renderer,"EntityRenderer","field_22228_r",4F);set(renderer,"EntityRenderer","field_22227_s",4F);set(player,"Entity","yOffset",1.62F);set(player,"EntityLiving","health",20);
            for(String n:new String[]{"posX","prevPosX","posZ","prevPosZ"}) set(player,"Entity",n,8.5D);
            for(String n:new String[]{"posY","prevPosY"}) set(player,"Entity",n,65.62D);
            Class<?> render=renderer.getClass();Method orient=method(render,"EntityRenderer","orientCamera",float.class),bob=method(render,"EntityRenderer","setupViewBobbing",float.class),fov=method(render,"EntityRenderer","getFOVModifier",float.class);
            List<String> cameras=new ArrayList<>(),bobs=new ArrayList<>(),mice=new ArrayList<>();
            for(float yaw:new float[]{0F,35F,90F,-179F}) for(float pitch:new float[]{0F,-35F,65F,90F}) {
                for(String n:new String[]{"rotationYaw","prevRotationYaw"}) set(player,"Entity",n,yaw);
                for(String n:new String[]{"rotationPitch","prevRotationPitch"}) set(player,"Entity",n,pitch);
                set(options,"GameSettings","thirdPersonView",true);Capture.reset();orient.invoke(renderer,0.5F);
                cameras.add("{\"yaw\":"+yaw+",\"pitch\":"+pitch+",\"matrix\":"+Arrays.toString(Capture.matrix)+",\"rays\":["+String.join(",",Capture.rays)+"]}");
            }
            set(player,"Entity","distanceWalkedModified",1.2F);set(player,"Entity","prevDistanceWalkedModified",1.1F);set(player,"EntityPlayer","field_775_e",0.06F);set(player,"EntityPlayer","field_774_f",0.08F);set(player,"EntityLiving","cameraPitch",0.5F);set(player,"EntityLiving","field_9328_R",1.5F);
            for(float alpha:new float[]{0F,0.25F,0.5F,0.75F,1F}) {Capture.reset();bob.invoke(renderer,alpha);bobs.add("{\"alpha\":"+alpha+",\"matrix\":"+Arrays.toString(Capture.matrix)+"}");}
            Class<?> entity=loader.loadClass(cls("Entity"));Method mouse=method(entity,"Entity","func_346_d",float.class,float.class);
            for(float[] delta:new float[][]{{100F,100F},{-300F,1000F},{25F,-2000F}}) {
                set(player,"Entity","rotationYaw",0F);set(player,"Entity","rotationPitch",0F);mouse.invoke(player,delta[0],delta[1]);
                mice.add("{\"dx\":"+delta[0]+",\"dy\":"+(-delta[1])+",\"yaw\":"+get(player,"Entity","rotationYaw")+",\"pitch\":"+get(player,"Entity","rotationPitch")+"}");
            }
            Capture.water=false;Object normalFov=fov.invoke(renderer,0.5F);Capture.water=true;Object waterFov=fov.invoke(renderer,0.5F);
            String json="{\"client_sha1\":\""+hash+"\",\"fov\":"+normalFov+",\"water_fov\":"+waterFov+",\"cameras\":["+String.join(",",cameras)+"],\"bobs\":["+String.join(",",bobs)+"],\"mouse\":["+String.join(",",mice)+"]}\n";
            Files.write(Paths.get(args[4]),json.getBytes("UTF-8"));
            System.out.println("Wrote "+(rows.size()-1)+" combat bones, "+cameras.size()+" cameras, "+bobs.size()+" bob matrices and "+mice.size()+" mouse samples; client "+hash);
        }
    }
}
