// Runs the original network interpolation, body/head tracking and gait bytecode.
// World/AI/physics callbacks are isolated; no game assets or class files exported.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

public final class TraceVanillaEntityAnimation {
    static Field field(Class<?> type, String name) throws Exception {
        for(Class<?> c=type;c!=null;c=c.getSuperclass()) try {
            Field f=c.getDeclaredField(name); f.setAccessible(true); return f;
        } catch(NoSuchFieldException ignored) {}
        throw new NoSuchFieldException(name);
    }
    static void set(Object o,String n,Object v) throws Exception { field(o.getClass(),n).set(o,v); }
    static float f(Object o,String n) throws Exception { return field(o.getClass(),n).getFloat(o); }
    static double d(Object o,String n) throws Exception { return field(o.getClass(),n).getDouble(o); }
    static class OracleLoader extends URLClassLoader {
        final Path jar;
        OracleLoader(URL[] urls,Path jar) { super(urls); this.jar=jar; }
        protected Class<?> findClass(String name) throws ClassNotFoundException {
            if(!Arrays.asList("sn","ls","xz").contains(name)) return super.findClass(name);
            try(JarFile file=new JarFile(jar.toFile())) {
                ClassNode c=new ClassNode();
                new ClassReader(file.getInputStream(file.getJarEntry(name+".class"))).accept(c,0);
                if(name.equals("ls")) c.access &= ~Opcodes.ACC_ABSTRACT;
                for(MethodNode m:c.methods) {
                    if(name.equals("sn") && m.name.equals("w_") && m.desc.equals("()V")) {
                        // Harness supplies previous-tick snapshots; skip unrelated entity events.
                        m.instructions.clear(); m.tryCatchBlocks.clear();
                        m.instructions.add(new InsnNode(Opcodes.RETURN));
                    }
                    if(name.equals("sn") && m.name.equals("e") && m.desc.equals("(DDD)V")) {
                        // Position write only; collision/world maintenance is outside this oracle.
                        m.instructions.clear(); m.tryCatchBlocks.clear();
                        for(int i=0;i<3;i++) {
                            m.instructions.add(new VarInsnNode(Opcodes.ALOAD,0));
                            m.instructions.add(new VarInsnNode(Opcodes.DLOAD,1+i*2));
                            m.instructions.add(new FieldInsnNode(Opcodes.PUTFIELD,"sn",new String[]{"aM","aN","aO"}[i],"D"));
                        }
                        m.instructions.add(new InsnNode(Opcodes.RETURN));
                    }
                    if(name.equals("ls") && m.name.equals("o") && m.desc.equals("()V")) {
                        // Preserve the exact interpolation prefix up to setRotation, then return.
                        JumpInsnNode initial=null; MethodInsnNode rotation=null;
                        for(AbstractInsnNode n:m.instructions) {
                            if(initial==null && n instanceof JumpInsnNode) initial=(JumpInsnNode)n;
                            if(n instanceof MethodInsnNode && ((MethodInsnNode)n).name.equals("c") && ((MethodInsnNode)n).desc.equals("(FF)V")) { rotation=(MethodInsnNode)n; break; }
                        }
                        if(initial==null || rotation==null) throw new IllegalStateException("Missing interpolation boundary");
                        while(rotation.getNext()!=null) m.instructions.remove(rotation.getNext());
                        m.instructions.add(initial.label);
                        m.instructions.add(new InsnNode(Opcodes.RETURN));
                        m.tryCatchBlocks.clear();
                    }
                    if(name.equals("xz") && m.name.equals("w_") && m.desc.equals("()V")) {
                        // Keep the original gait epilogue, excluding the unrelated player update.
                        for(AbstractInsnNode n:m.instructions.toArray()) if(n instanceof MethodInsnNode && n.getOpcode()==Opcodes.INVOKESPECIAL && ((MethodInsnNode)n).name.equals("w_")) m.instructions.set(n,new InsnNode(Opcodes.POP));
                    }
                    m.localVariables=null;
                }
                ClassWriter writer=new ClassWriter(ClassWriter.COMPUTE_MAXS); c.accept(writer);
                byte[] bytes=writer.toByteArray(); return defineClass(name,bytes,0,bytes.length);
            } catch(Exception e) { throw new ClassNotFoundException(name,e); }
        }
    }
    public static void main(String[] args) throws Exception {
        Path jar=Paths.get(args[0]);
        byte[] digest=java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(jar));
        StringBuilder hash=new StringBuilder(); for(byte b:digest) hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected vanilla b1.7.3");
        List<URL> urls=new ArrayList<>(); urls.add(jar.toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {
            files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});
        }
        Field unsafeField=sun.misc.Unsafe.class.getDeclaredField("theUnsafe"); unsafeField.setAccessible(true);
        sun.misc.Unsafe unsafe=(sun.misc.Unsafe)unsafeField.get(null);
        List<String> rows=new ArrayList<>();
        rows.add("scenario,tick,x,y,z,yaw,pitch,body_yaw,previous_yaw,previous_pitch,previous_body_yaw,previous_amount,amount,phase");
        try(OracleLoader loader=new OracleLoader(urls.toArray(new URL[0]),jar)) {
            Class<?> living=loader.loadClass("ls"), player=loader.loadClass("xz");
            Method target=living.getMethod("a",double.class,double.class,double.class,float.class,float.class,int.class);
            // Wrap in both directions, pitch through zero, stand/turn, stride, stop,
            // and change target mid-interpolation. Values use protocol angle steps.
            for(int scenario=0;scenario<6;scenario++) {
                Object e=unsafe.allocateInstance(living), gait=unsafe.allocateInstance(player);
                float yaw=new float[]{179F,-179F,0F,90F,0F,170F}[scenario];
                set(e,"aS",yaw); set(e,"H",yaw); set(e,"aT",0F);
                for(int tick=1;tick<=18;tick++) {
                    if(tick==1 || tick==4 || tick==7 || (scenario==5 && tick==2)) {
                        double x=d(e,"aM"),z=d(e,"aO");
                        float angle=yaw, pitch=0F;
                        if(scenario==0) { angle=-179F; pitch=-1.40625F; }
                        if(scenario==1) { angle=179F; pitch=1.40625F; }
                        if(scenario==2) { x+=0.375; angle=0F; pitch=-22.5F; }
                        if(scenario==3) { z+=0.75; angle=90F; pitch=22.5F; }
                        if(scenario==4) angle=tick==1?120F:-120F;
                        if(scenario==5) { x+=0.1875; z-=0.375; angle=tick==1?-170F:170F; pitch=tick==1?-45F:45F; }
                        target.invoke(e,x,0.,z,angle,pitch,3);
                    }
                    for(String[] pair:new String[][]{{"aJ","aM"},{"aK","aN"},{"aL","aO"},{"aU","aS"},{"aV","aT"},{"I","H"}}) set(e,pair[0],field(living,pair[1]).get(e));
                    living.getMethod("w_").invoke(e);
                    for(String n:new String[]{"aJ","aL","aM","aO"}) set(gait,n,field(living,n).get(e));
                    player.getMethod("w_").invoke(gait);
                    rows.add(scenario+","+tick+","+d(e,"aM")+","+d(e,"aN")+","+d(e,"aO")+","+f(e,"aS")+","+f(e,"aT")+","+f(e,"H")+","+f(e,"aU")+","+f(e,"aV")+","+f(e,"I")+","+f(gait,"ak")+","+f(gait,"al")+","+f(gait,"am"));
                }
            }
        }
        Files.write(Paths.get(args[2]),(String.join("\n",rows)+"\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
        System.out.println("Wrote "+(rows.size()-1)+" original interpolation/body/gait ticks; client SHA-1 "+hash);
        if(args.length>3) try(OracleLoader loader=new OracleLoader(urls.toArray(new URL[0]),jar)) {
            List<String> poses=new ArrayList<>(); poses.add("kind,part,phase,amount,age,head,pitch,x,y,z");
            String[] models={"fh","eh","mw","ea","hh","il","sc","td"};
            int[] kinds={0,90,91,91,92,50,52,93};
            String[][] parts={{"a","b","c","d","f","e","g"},{"d","e","f","g","h","i"},{"d","e","f","g","h","i"},{"d","e","f","g","h","i"},{"d","e","f","g","h","i"},{"a","c","d","e","f","g"},{"a","b","c","d","e","f","g","h","i","j","k"},{"b","a","g","h","c","d","e","f"}};
            for(int model=0;model<models.length;model++) for(int sample=0;sample<5;sample++) {
                Class<?> type=loader.loadClass(models[model]); Object m=type.getConstructor().newInstance();
                float phase=new float[]{0F,0.7F,3F,7F,12F}[sample], amount=new float[]{0F,0.2F,0.7F,1F,0.3F}[sample];
                float age=models[model].equals("td")?0F:8F;
                type.getMethod("b",float.class,float.class,float.class,float.class,float.class,float.class).invoke(m,phase,amount,age,20F,-15F,0.0625F);
                for(int part=0;part<parts[model].length;part++) {
                    Object bone=field(type,parts[model][part]).get(m);
                    poses.add(kinds[model]+","+(part+(model==3?6:0))+","+phase+","+amount+",8,20,-15,"+f(bone,"d")+","+f(bone,"e")+","+f(bone,"f"));
                }
            }
            Files.write(Paths.get(args[3]),(String.join("\n",poses)+"\n").getBytes(java.nio.charset.StandardCharsets.UTF_8));
            System.out.println("Wrote "+(poses.size()-1)+" original model bone poses.");
        }
    }
}
