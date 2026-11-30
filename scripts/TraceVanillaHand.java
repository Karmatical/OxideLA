// Executes original ItemRenderer hand transforms and equip ticks without OpenGL.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import sun.misc.Unsafe;

public class TraceVanillaHand extends TraceVanillaCombatCamera {
    public static class HandGL extends Capture {
        static Deque<double[]> stack=new ArrayDeque<>();
        static double[] captured;
        public static void begin(){reset();stack.clear();captured=null;}
        public static void glPushMatrix(){stack.push(matrix.clone());}
        public static void glPopMatrix(){matrix=stack.pop();}
        public static void glScalef(float x,float y,float z){double[] s=new double[16];s[0]=x;s[5]=y;s[10]=z;s[15]=1;multiply(s);}
        public static void glEnable(int state){} public static void glDisable(int state){}
        public static void glBindTexture(int target,int texture){} public static void glColor4f(float r,float g,float b,float a){}
        public static void lighting(){}
        public static int texture(Object engine,Object url,Object fallback){return 0;}
        public static Object renderer(Object manager,Object entity){return null;}
        public static void item(Object renderer,Object entity,Object stack){captured=matrix.clone();}
        public static void arm(Object renderer){captured=matrix.clone();}
    }
    static class HandLoader extends OracleLoader {
        HandLoader(URL[] urls,Path jar){super(urls,jar);}
        @Override protected Class<?> findClass(String name)throws ClassNotFoundException {
            if(!name.equals(cls("World"))&&!name.equals(cls("ItemRenderer")))return super.findClass(name);
            try(JarFile file=new JarFile(jar.toFile())) {
                ClassNode c=new ClassNode();new ClassReader(file.getInputStream(file.getJarEntry(name+".class"))).accept(c,0);
                for(MethodNode m:c.methods) {
                    if(name.equals(cls("World"))&&m.desc.equals("(III)F")) {
                        m.instructions.clear();m.tryCatchBlocks.clear();m.localVariables=null;
                        m.instructions.add(new InsnNode(Opcodes.FCONST_1));m.instructions.add(new InsnNode(Opcodes.FRETURN));
                    }
                    if(name.equals(cls("ItemRenderer"))&&m.name.equals(methods.get("ItemRenderer.renderItemInFirstPerson"))&&m.desc.equals("(F)V")) {
                        for(AbstractInsnNode instruction:m.instructions.toArray()) {
                            if(instruction instanceof FieldInsnNode) {
                                FieldInsnNode f=(FieldInsnNode)instruction;
                                if(f.getOpcode()==Opcodes.GETSTATIC&&f.owner.equals(cls("RenderManager")))m.instructions.set(f,new InsnNode(Opcodes.ACONST_NULL));
                            }
                            if(!(instruction instanceof MethodInsnNode))continue;
                            MethodInsnNode call=(MethodInsnNode)instruction;
                            if(call.owner.equals("org/lwjgl/opengl/GL11")||call.owner.equals("org/lwjgl/opengl/GL12")){call.owner="TraceVanillaHand$HandGL";continue;}
                            String replacement=null,desc=null;
                            if(call.owner.equals(cls("RenderHelper"))){replacement="lighting";desc="()V";}
                            if(call.owner.equals(cls("RenderEngine"))&&call.desc.endsWith("Ljava/lang/String;Ljava/lang/String;)I")){replacement="texture";desc="(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)I";}
                            if(call.owner.equals(cls("RenderManager"))){replacement="renderer";desc="(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";m.instructions.insert(call,new TypeInsnNode(Opcodes.CHECKCAST,cls("Render")));}
                            if(call.owner.equals(cls("RenderPlayer"))&&call.name.equals(methods.get("RenderPlayer.drawFirstPersonHand"))){replacement="arm";desc="(Ljava/lang/Object;)V";}
                            if(call.owner.equals(cls("ItemRenderer"))&&call.desc.equals("(L"+cls("EntityLiving")+";L"+cls("ItemStack")+";)V")){replacement="item";desc="(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V";}
                            if(replacement!=null){call.setOpcode(Opcodes.INVOKESTATIC);call.owner="TraceVanillaHand$HandGL";call.name=replacement;call.desc=desc;call.itf=false;}
                        }
                    }
                }
                ClassWriter writer=new ClassWriter(ClassWriter.COMPUTE_MAXS);c.accept(writer);byte[] bytes=writer.toByteArray();return defineClass(name,bytes,0,bytes.length);
            }catch(Exception e){throw new ClassNotFoundException(name,e);}
        }
    }
    public static void main(String[] args)throws Exception {
        Path jar=Paths.get(args[0]);StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(jar)))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
        mappings(Paths.get(args[2]));Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);unsafe=(Unsafe)u.get(null);
        List<URL> urls=new ArrayList<>();urls.add(jar.toUri().toURL());try(java.util.stream.Stream<Path> files=Files.walk(Paths.get(args[1]))){files.filter(p->p.toString().endsWith(".jar")).forEach(p->{try{urls.add(p.toUri().toURL());}catch(Exception e){throw new RuntimeException(e);}});}
        List<String> matrices=new ArrayList<>(),equips=new ArrayList<>();
        try(HandLoader loader=new HandLoader(urls.toArray(new URL[0]),jar)) {
            Class.forName(cls("Block"),true,loader);
            Object mc=allocate(loader,"Minecraft"),player=allocate(loader,"EntityPlayerSP"),renderer=allocate(loader,"ItemRenderer");
            set(mc,"Minecraft","thePlayer",player);set(mc,"Minecraft","theWorld",allocate(loader,"World"));set(renderer,"ItemRenderer","mc",mc);
            Constructor<?> stack=loader.loadClass(cls("ItemStack")).getConstructor(int.class,int.class,int.class);
            Method render=method(renderer.getClass(),"ItemRenderer","renderItemInFirstPerson",float.class);
            for(int id:new int[]{0,1,278,346})for(float progress:new float[]{0F,0.0625F,0.125F,0.25F,0.5F,0.75F,0.875F,0.9375F,0.9999F})for(float equip:new float[]{0F,0.4F,1F}) {
                set(renderer,"ItemRenderer","itemToRender",id==0?null:stack.newInstance(id,16,0));set(renderer,"ItemRenderer","equippedProgress",equip);set(renderer,"ItemRenderer","prevEquippedProgress",equip);
                set(player,"EntityLiving","swingProgress",progress);set(player,"EntityLiving","prevSwingProgress",progress);
                HandGL.begin();render.invoke(renderer,0.5F);if(HandGL.captured==null)throw new IllegalStateException("Hand did not render");
                matrices.add("{\"item\":"+id+",\"progress\":"+progress+",\"equip\":"+equip+",\"matrix\":"+Arrays.toString(HandGL.captured)+"}");
            }
            Object inventory=loader.loadClass(cls("InventoryPlayer")).getConstructor(loader.loadClass(cls("EntityPlayer"))).newInstance(player);
            set(player,"EntityPlayer","inventory",inventory);Object[] slots=(Object[])get(inventory,"InventoryPlayer","mainInventory");
            Method update=method(renderer.getClass(),"ItemRenderer","updateEquippedItem");
            Method reset=method(renderer.getClass(),"ItemRenderer","func_9449_b");
            for(String scenario:new String[]{"initial","switch","placement","tool_wear"}) {
                int id=scenario.equals("tool_wear")?278:1;Object held=stack.newInstance(id,16,0);slots[0]=held;
                set(renderer,"ItemRenderer","itemToRender",scenario.equals("initial")?null:held);
                set(renderer,"ItemRenderer","equippedProgress",scenario.equals("initial")?0F:1F);set(renderer,"ItemRenderer","prevEquippedProgress",scenario.equals("initial")?0F:1F);
                set(renderer,"ItemRenderer","field_20099_f",0);
                for(int tick=1;tick<=8;tick++) {
                    if(scenario.equals("switch")&&tick==1){held=stack.newInstance(5,16,0);slots[0]=held;id=5;}
                    if(scenario.equals("placement")&&tick==1)reset.invoke(renderer);
                    if(scenario.equals("tool_wear"))set(held,"ItemStack","itemDamage",tick);
                    update.invoke(renderer);Object visible=get(renderer,"ItemRenderer","itemToRender");
                    equips.add("{\"scenario\":\""+scenario+"\",\"tick\":"+tick+",\"held\":"+id+",\"damage\":"+(scenario.equals("tool_wear")?tick:0)+",\"visible\":"+(visible==null?0:get(visible,"ItemStack","itemID"))+",\"previous\":"+get(renderer,"ItemRenderer","prevEquippedProgress")+",\"current\":"+get(renderer,"ItemRenderer","equippedProgress")+"}");
                }
            }
        }
        Files.write(Paths.get(args[3]),("{\"client_sha1\":\""+hash+"\",\"matrices\":["+String.join(",",matrices)+"],\"equip_ticks\":["+String.join(",",equips)+"]}\n").getBytes("UTF-8"));
        System.out.println("Wrote "+matrices.size()+" original hand matrices and "+equips.size()+" equip ticks");
    }
}
