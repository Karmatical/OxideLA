// Executes original b1.7.3 sleeping-camera and mounted ModelBiped bytecode.
// Uses the GL capture adapter from TraceVanillaCombatCamera; no window is opened.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import sun.misc.Unsafe;

public class TraceVanillaPoses extends TraceVanillaCombatCamera {
    public static int bedFacing;
    static class PoseLoader extends OracleLoader {
        PoseLoader(URL[] urls, Path jar) { super(urls, jar); }
        @Override protected Class<?> findClass(String name) throws ClassNotFoundException {
            if(!name.equals(cls("World"))) return super.findClass(name);
            try(JarFile file=new JarFile(jar.toFile())) {
                ClassNode c=new ClassNode(); new ClassReader(file.getInputStream(file.getJarEntry(name+".class"))).accept(c,0);
                for(MethodNode m:c.methods) {
                    if(m.desc.equals("(III)I") && (m.name.equals(methods.get("IBlockAccess.getBlockId")) || m.name.equals(methods.get("IBlockAccess.getBlockMetadata")))) {
                        boolean metadata=m.name.equals(methods.get("IBlockAccess.getBlockMetadata"));
                        m.instructions.clear(); m.tryCatchBlocks.clear(); m.localVariables=null;
                        if(metadata) m.instructions.add(new FieldInsnNode(Opcodes.GETSTATIC,"TraceVanillaPoses","bedFacing","I"));
                        else m.instructions.add(new IntInsnNode(Opcodes.BIPUSH,26));
                        m.instructions.add(new InsnNode(Opcodes.IRETURN));
                    }
                }
                ClassWriter writer=new ClassWriter(ClassWriter.COMPUTE_MAXS);c.accept(writer);
                byte[] bytes=writer.toByteArray();return defineClass(name,bytes,0,bytes.length);
            } catch(Exception e) {throw new ClassNotFoundException(name,e);}
        }
    }
    public static void main(String[] args) throws Exception {
        Path jar=Paths.get(args[0]);
        StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(jar)))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
        mappings(Paths.get(args[2]));Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);unsafe=(Unsafe)u.get(null);
        List<URL> urls=new ArrayList<>();urls.add(jar.toUri().toURL());
        try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))) {files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
        List<String> cameras=new ArrayList<>(),bones=new ArrayList<>(),models=new ArrayList<>(),normalBlocks=new ArrayList<>();
        try(PoseLoader loader=new PoseLoader(urls.toArray(new URL[0]),jar)) {
            Class<?> blockType=loader.loadClass(cls("Block"));
            Object[] blocks=(Object[])field(blockType,fields.get("Block.blocksList")).get(null);
            Method normal=method(blockType,"Block","renderAsNormalBlock");
            Method opaqueMaterial=method(loader.loadClass(cls("Material")),"Material","getIsTranslucent");
            for(int id=0;id<blocks.length;id++)if(blocks[id]!=null && (Boolean)normal.invoke(blocks[id]) && (Boolean)opaqueMaterial.invoke(get(blocks[id],"Block","blockMaterial")))normalBlocks.add(Integer.toString(id));
            Object mc=allocate(loader,"Minecraft"),options=allocate(loader,"GameSettings"),renderer=allocate(loader,"EntityRenderer"),player=allocate(loader,"EntityPlayerSP");
            set(mc,"Minecraft","gameSettings",options);set(mc,"Minecraft","renderViewEntity",player);
            set(mc,"Minecraft","theWorld",allocate(loader,"World"));set(mc,"Minecraft","renderGlobal",allocate(loader,"RenderGlobal"));set(renderer,"EntityRenderer","mc",mc);
            set(player,"Entity","yOffset",0.2F);set(player,"EntityPlayer","sleeping",true);
            set(player,"EntityLiving","health",20);
            for(String n:new String[]{"rotationYaw","prevRotationYaw"})set(player,"Entity",n,35F);
            for(String n:new String[]{"rotationPitch","prevRotationPitch"})set(player,"Entity",n,25F);
            Method orient=method(renderer.getClass(),"EntityRenderer","orientCamera",float.class);
            for(bedFacing=0;bedFacing<4;bedFacing++) {
                Capture.reset();orient.invoke(renderer,0.5F);
                cameras.add("{\"direction\":"+bedFacing+",\"matrix\":"+Arrays.toString(Capture.matrix)+"}");
            }
            Object renderPlayer=allocate(loader,"RenderPlayer");
            Object coordinates=loader.loadClass(cls("ChunkCoordinates")).getConstructor(int.class,int.class,int.class).newInstance(0,0,0);
            set(player,"EntityPlayer","bedChunkCoordinates",coordinates);set(player,"Entity","worldObj",get(mc,"Minecraft","theWorld"));
            Method translate=method(renderPlayer.getClass(),"RenderPlayer","func_22016_b",loader.loadClass(cls("EntityPlayer")),double.class,double.class,double.class);
            Method rotate=method(renderPlayer.getClass(),"RenderPlayer","func_22017_a",loader.loadClass(cls("EntityPlayer")),float.class,float.class,float.class);
            float[][] offsets={{0,0,-1.8F},{1.8F,0,0},{0,0,1.8F},{-1.8F,0,0}};
            for(bedFacing=0;bedFacing<4;bedFacing++) {
                set(player,"EntityPlayer","field_22063_x",offsets[bedFacing][0]);set(player,"EntityPlayer","field_22062_y",0F);set(player,"EntityPlayer","field_22061_z",offsets[bedFacing][2]);
                Capture.reset();translate.invoke(renderPlayer,player,0D,-(double)0.2F,0D);rotate.invoke(renderPlayer,player,0F,35F,0.5F);
                models.add("{\"direction\":"+bedFacing+",\"matrix\":"+Arrays.toString(Capture.matrix)+"}");
            }
            Class<?> model=loader.loadClass(cls("ModelBiped"));
            String[] parts={"bipedHead","bipedHeadwear","bipedBody","bipedRightArm","bipedRightLeg","bipedLeftArm","bipedLeftLeg"};
            for(boolean sneak:new boolean[]{false,true})for(float progress:new float[]{0F,0.25F,0.75F}) {
                Object m=model.getConstructor().newInstance();set(m,"ModelBase","isRiding",true);set(m,"ModelBase","onGround",progress);set(m,"ModelBiped","isSneak",sneak);
                method(model,"ModelBase","setRotationAngles",float.class,float.class,float.class,float.class,float.class,float.class).invoke(m,3F,0.7F,8F,20F,35F,0.0625F);
                for(int i=0;i<parts.length;i++) {
                    Object bone=get(m,"ModelBiped",parts[i]);
                    bones.add("{\"sneak\":"+sneak+",\"progress\":"+progress+",\"part\":"+i+",\"rotation\":["+get(bone,"ModelRenderer","rotateAngleX")+","+get(bone,"ModelRenderer","rotateAngleY")+","+get(bone,"ModelRenderer","rotateAngleZ")+"],\"pivot\":["+get(bone,"ModelRenderer","rotationPointX")+","+get(bone,"ModelRenderer","rotationPointY")+","+get(bone,"ModelRenderer","rotationPointZ")+"]}");
                }
            }
        }
        Files.write(Paths.get(args[3]),("{\"client_sha1\":\""+hash+"\",\"normal_blocks\":["+String.join(",",normalBlocks)+"],\"sleeping_cameras\":["+String.join(",",cameras)+"],\"sleeping_models\":["+String.join(",",models)+"],\"riding_bones\":["+String.join(",",bones)+"]}\n").getBytes("UTF-8"));
        System.out.println("Wrote "+cameras.size()+" camera matrices, "+models.size()+" sleeping frames, "+bones.size()+" mounted bones and "+normalBlocks.size()+" opaque-normal block IDs");
    }
}
