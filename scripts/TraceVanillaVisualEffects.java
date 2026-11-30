// Execute RetroMCP's remapped classes; capture GL/Tessellator calls without a GPU.
// Only numeric geometry, timings and particle traces are exported.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.nio.file.Path;
import java.security.*;
import java.util.*;
import java.util.jar.*;
import net.minecraft.src.*;
import net.minecraft.client.Minecraft;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import sun.misc.Unsafe;

public class TraceVanillaVisualEffects {
    static Unsafe unsafe;
    static Field field(Class<?> c, String name) throws Exception {
        for (; c != null; c = c.getSuperclass()) try {
            Field f=c.getDeclaredField(name); f.setAccessible(true); return f;
        } catch (NoSuchFieldException ignored) {}
        throw new NoSuchFieldException(name);
    }
    static Object alloc(Class<?> c) throws Exception { return unsafe.allocateInstance(c); }
    public static class WorldProbe extends World {
        boolean wet;
        public WorldProbe() { super((World)null, (WorldProvider)null); }
        public Material getBlockMaterial(int x,int y,int z) { return wet ? Material.water : Material.air; }
        public float getLightBrightness(int x,int y,int z) { return 1F; }
        public void playSoundAtEntity(Entity e,String s,float v,float p) {}
        public void spawnParticle(String s,double x,double y,double z,double vx,double vy,double vz) {
            entries.add("[\""+s+"\","+x+","+y+","+z+","+vx+","+vy+","+vz+"]");
        }
    }
    public static class EntryProbe extends Entity {
        public EntryProbe(World w) { super(w); }
        public void setSize(float w,float h) { super.setSize(w,h); }
        protected void entityInit() {}
        protected void readEntityFromNBT(NBTTagCompound n) {}
        protected void writeEntityToNBT(NBTTagCompound n) {}
        public boolean handleWaterMovement() { return ((WorldProbe)worldObj).wet; }
        public boolean handleLavaMovement() { return false; }
    }
    public static class BubbleProbe extends EntityBubbleFX {
        public BubbleProbe(World w) { super(w,8.5,3,8.5,0,0,0); }
        public void moveEntity(double x,double y,double z) { posX+=x; posY+=y; posZ+=z; }
    }
    public static class McProbe extends Minecraft {
        public McProbe() { super(null,null,null,1,1,false); }
        public void displayUnexpectedThrowable(UnexpectedThrowable t) {}
    }
    static List<String> entries = new ArrayList<>();
    public static class Capture {
        static double[] matrix;
        static Deque<double[]> stack = new ArrayDeque<>();
        static List<String> vertices;
        static String pickup;
        static void reset() { matrix=new double[16];for(int i=0;i<4;i++)matrix[i*5]=1;stack.clear();vertices=new ArrayList<>(); }
        static void multiply(double[] b) {
            double[] a=new double[16];
            for(int c=0;c<4;c++)for(int r=0;r<4;r++)for(int k=0;k<4;k++)a[c*4+r]+=matrix[k*4+r]*b[c*4+k];
            matrix=a;
        }
        public static void glPushMatrix() { stack.push(matrix.clone()); }
        public static void glPopMatrix() { matrix=stack.pop(); }
        public static void glDisable(int v) {}
        public static void glEnable(int v) {}
        public static void glBlendFunc(int a,int b) {}
        public static void glColor4f(float a,float b,float c,float d) {}
        public static void glTranslatef(float x,float y,float z) {
            double[] a=new double[16];for(int i=0;i<4;i++)a[i*5]=1;a[12]=x;a[13]=y;a[14]=z;multiply(a);
        }
        public static void glScalef(float x,float y,float z) { multiply(new double[]{x,0,0,0,0,y,0,0,0,0,z,0,0,0,0,1}); }
        public static void glRotatef(float deg,float x,float y,float z) {
            double c=Math.cos(Math.toRadians(deg)),s=Math.sin(Math.toRadians(deg));
            if(y!=1F)throw new AssertionError("Unexpected rotation");
            multiply(new double[]{c,0,-s,0,0,1,0,0,s,0,c,0,0,0,0,1});
        }
        static double[] point(double x,double y,double z) { return new double[]{matrix[0]*x+matrix[4]*y+matrix[8]*z+matrix[12],matrix[1]*x+matrix[5]*y+matrix[9]*z+matrix[13],matrix[2]*x+matrix[6]*y+matrix[10]*z+matrix[14]}; }
        public static void start(Object tess) {}
        public static void draw(Object tess) {}
        public static void vertex(Object tess,double x,double y,double z,double u,double v) {
            double[] p=point(x,y,z);vertices.add("["+p[0]+","+p[1]+","+p[2]+","+u+","+v+"]");
        }
        public static void item(Object renderer,Object font,Object engine,Object stack,int x,int y) {
            for(int[] p:new int[][]{{x,y+16},{x+16,y+16},{x+16,y},{x,y}})vertices.add(Arrays.toString(point(p[0],p[1],0)));
        }
        public static void overlay(Object a,Object b,Object c,Object d,int x,int y) {}
        public static void pickup(Object manager,Object entity,double x,double y,double z,float yaw,float partial) { pickup="["+x+","+y+","+z+"]"; }
    }
    static class Loader extends URLClassLoader {
        final Path jar;
        Loader(Path jar) throws Exception { super(new URL[]{jar.toUri().toURL()},TraceVanillaVisualEffects.class.getClassLoader());this.jar=jar; }
        public Class<?> loadClass(String name) throws ClassNotFoundException {
            if(Arrays.asList("net.minecraft.src.Render","net.minecraft.src.ItemRenderer","net.minecraft.src.GuiIngame","net.minecraft.src.EntityPickupFX").contains(name)) {
                Class<?> c=findLoadedClass(name);return c==null?findClass(name):c;
            }
            return super.loadClass(name);
        }
        protected Class<?> findClass(String name) throws ClassNotFoundException {
            try(JarFile file=new JarFile(jar.toFile())) {
                ClassNode c=new ClassNode();new ClassReader(file.getInputStream(file.getJarEntry(name.replace('.','/')+".class"))).accept(c,0);
                c.access&=~Opcodes.ACC_ABSTRACT;
                for(MethodNode m:c.methods) {
                    if(name.endsWith(".Render") && m.name.equals("loadTexture")) {
                        m.instructions.clear();m.tryCatchBlocks.clear();m.localVariables=null;m.instructions.add(new InsnNode(Opcodes.RETURN));continue;
                    }
                    for(AbstractInsnNode n:m.instructions.toArray()) {
                        if(n instanceof FieldInsnNode) {
                            FieldInsnNode f=(FieldInsnNode)n;
                            if(name.endsWith(".EntityPickupFX")&&f.owner.equals("net/minecraft/src/RenderManager")&&f.name.equals("instance"))m.instructions.set(f,new InsnNode(Opcodes.ACONST_NULL));
                        }
                        if(!(n instanceof MethodInsnNode))continue;
                        MethodInsnNode call=(MethodInsnNode)n;
                        if(call.owner.equals("org/lwjgl/opengl/GL11")) {call.owner="TraceVanillaVisualEffects$Capture";continue;}
                        if(call.owner.equals("net/minecraft/src/Tessellator")) {
                            if(call.name.equals("startDrawingQuads")) {call.name="start";call.desc="(Ljava/lang/Object;)V";}
                            else if(call.name.equals("draw")) {call.name="draw";call.desc="(Ljava/lang/Object;)V";}
                            else if(call.name.equals("addVertexWithUV")) {call.name="vertex";call.desc="(Ljava/lang/Object;DDDDD)V";}
                            else continue;
                        } else if(call.owner.equals("net/minecraft/src/RenderItem") && (call.name.equals("renderItemIntoGUI")||call.name.equals("renderItemOverlayIntoGUI"))) {
                            call.name=call.name.equals("renderItemIntoGUI")?"item":"overlay";call.desc="(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;II)V";
                        } else if(call.owner.equals("net/minecraft/src/RenderManager")&&call.name.equals("renderEntityWithPosYaw")) {
                            call.name="pickup";call.desc="(Ljava/lang/Object;Ljava/lang/Object;DDDFF)V";
                        } else continue;
                        call.owner="TraceVanillaVisualEffects$Capture";call.setOpcode(Opcodes.INVOKESTATIC);call.itf=false;
                    }
                }
                ClassWriter w=new ClassWriter(ClassWriter.COMPUTE_MAXS);c.accept(w);byte[] b=w.toByteArray();return defineClass(name,b,0,b.length);
            } catch(Exception e) {throw new ClassNotFoundException(name,e);}
        }
    }
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong vanilla client");
        Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);unsafe=(Unsafe)f.get(null);
        Class.forName("net.minecraft.src.Block");
        WorldProbe world=(WorldProbe)alloc(WorldProbe.class);world.multiplayerWorld=true;world.wet=true;
        EntryProbe entity=new EntryProbe(world);entity.setSize(0.6F,1.8F);entity.setPosition(8.5,3,8.5);entity.motionX=0.1;entity.motionY=-0.2;entity.motionZ=-0.1;
        field(Entity.class,"isFirstUpdate").setBoolean(entity,false);field(Entity.class,"rand").set(entity,new Random(173));entity.onEntityUpdate();
        List<String> bubbles=new ArrayList<>();BubbleProbe bubble=new BubbleProbe(world);bubble.motionX=0.1;bubble.motionY=0.2;bubble.motionZ=-0.1;field(EntityFX.class,"particleMaxAge").setInt(bubble,100);
        for(int tick=1;tick<=10;tick++) {bubble.onUpdate();bubbles.add("["+tick+","+bubble.posX+","+bubble.posY+","+bubble.posZ+","+bubble.motionX+","+bubble.motionY+","+bubble.motionZ+"]");}
        List<String> fires=new ArrayList<>(),hud=new ArrayList<>(),pickups=new ArrayList<>();String overlay;
        try(Loader loader=new Loader(Paths.get(args[1]))) {
            Class<?> render=loader.loadClass("net.minecraft.src.Render");Object renderer=alloc(render);RenderManager manager=(RenderManager)alloc(RenderManager.class);field(render,"renderManager").set(renderer,manager);
            Method fire=render.getDeclaredMethod("renderEntityOnFire",Entity.class,double.class,double.class,double.class,float.class);fire.setAccessible(true);
            for(float[] dims:new float[][]{{0.6F,1.8F},{0.9F,1.3F},{4F,4F}})for(float yaw:new float[]{0F,90F}) {
                entity.setSize(dims[0],dims[1]);entity.setPosition(0,0,0);manager.playerViewY=yaw;Capture.reset();fire.invoke(renderer,entity,0D,0D,0D,0F);
                fires.add("{\"width\":"+dims[0]+",\"height\":"+dims[1]+",\"yaw\":"+yaw+",\"vertices\":["+String.join(",",Capture.vertices)+"]}");
            }
            Class<?> hand=loader.loadClass("net.minecraft.src.ItemRenderer");Object itemRenderer=alloc(hand);Method fp=hand.getDeclaredMethod("renderFireInFirstPerson",float.class);fp.setAccessible(true);Capture.reset();fp.invoke(itemRenderer,0F);overlay="["+String.join(",",Capture.vertices)+"]";
            McProbe mc=(McProbe)alloc(McProbe.class);mc.thePlayer=(EntityPlayerSP)alloc(EntityPlayerSP.class);mc.thePlayer.inventory=new InventoryPlayer(mc.thePlayer);ItemStack item=new ItemStack(1,1,0);mc.thePlayer.inventory.mainInventory[0]=item;
            Class<?> gui=loader.loadClass("net.minecraft.src.GuiIngame");Object screen=alloc(gui);field(gui,"mc").set(screen,mc);Method slot=gui.getDeclaredMethod("renderInventorySlot",int.class,int.class,int.class,float.class);slot.setAccessible(true);
            for(int ticks=0;ticks<=5;ticks++)for(float partial:new float[]{0F,0.5F,1F}) {item.animationsToGo=ticks;Capture.reset();slot.invoke(screen,0,10,20,partial);hud.add("{\"ticks\":"+ticks+",\"partial\":"+partial+",\"vertices\":["+String.join(",",Capture.vertices)+"]}");}
            entity.setPosition(10,4,10);entity.lastTickPosX=8;entity.lastTickPosY=3;entity.lastTickPosZ=8;
            EntityItem drop=new EntityItem(world,2,2,2,new ItemStack(1,1,0));Class<?> fx=loader.loadClass("net.minecraft.src.EntityPickupFX");Object pickup=fx.getConstructor(World.class,Entity.class,Entity.class,float.class).newInstance(world,drop,entity,-0.5F);Method draw=fx.getMethod("renderParticle",Tessellator.class,float.class,float.class,float.class,float.class,float.class,float.class);
            for(int age=0;age<3;age++) {for(float partial:new float[]{0F,0.5F,1F}) {Capture.reset();draw.invoke(pickup,null,partial,0F,0F,0F,0F,0F);pickups.add("{\"age\":"+age+",\"partial\":"+partial+",\"position\":"+Capture.pickup+"}");}fx.getMethod("onUpdate").invoke(pickup);}
        }
        String json="{\"client_sha1\":\""+hash+"\",\"entry\":["+String.join(",",entries)+"],\"bubbles\":["+String.join(",",bubbles)+"],\"fire\":["+String.join(",",fires)+"],\"first_person_fire\":"+overlay+",\"hud\":["+String.join(",",hud)+"],\"pickups\":["+String.join(",",pickups)+"]}\n";
        Files.write(Paths.get(args[2]),json.getBytes("UTF-8"));
    }
}
