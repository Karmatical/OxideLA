// Execute RetroMCP lava TextureFX, GuiFurnace, door callbacks and player status.
// Compile alongside TraceVanillaVisualEffects; exports numeric reference data only.
import java.lang.reflect.*;
import java.net.*;
import java.nio.file.*;
import java.nio.file.Path;
import java.security.*;
import java.util.*;
import java.util.jar.*;
import net.minecraft.src.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import sun.misc.Unsafe;

public class TraceVanillaLavaFurnace {
    static Field field(Class<?> c,String name)throws Exception{return TraceVanillaVisualEffects.field(c,name);}
    static Object alloc(Class<?> c)throws Exception{return TraceVanillaVisualEffects.alloc(c);}
    static List<String> rects=new ArrayList<>(),sounds=new ArrayList<>();
    public static class Capture {
        public static void glColor4f(float r,float g,float b,float a){}
        public static void rect(Object gui,int x,int y,int u,int v,int w,int h){rects.add("["+x+","+y+","+u+","+v+","+w+","+h+"]");}
    }
    public static class Engine extends RenderEngine {
        public Engine(){super(null,null);}
        public int getTexture(String name){return 0;}
        public void bindTexture(int id){}
    }
    public static class WorldProbe extends World {
        int id,meta;
        public WorldProbe(){super((World)null,(WorldProvider)null);}
        public int getBlockId(int x,int y,int z){return y==10||y==9||y==11?id:0;}
        public int getBlockMetadata(int x,int y,int z){return y==10?meta:meta&7;}
        public void setBlockMetadataWithNotify(int x,int y,int z,int value){}
        public void markBlocksDirty(int a,int b,int c,int d,int e,int f){}
        public void func_28107_a(EntityPlayer player,int effect,int x,int y,int z,int data){sounds.add("["+effect+","+x+","+y+","+z+"]");}
        public void playSoundAtEntity(Entity entity,String name,float volume,float pitch){sounds.add("[\""+name+"\","+volume+","+pitch+"]");}
    }
    public static class HurtProbe extends EntityPlayerSP {
        public HurtProbe(){super(null,null,null,0);}
        public boolean attackEntityFrom(Entity e,int damage){return false;}
        public void onDeath(Entity e){}
        public void addStat(StatBase stat,int amount){}
    }
    static class Loader extends URLClassLoader {
        Path jar;
        Loader(Path jar)throws Exception{super(new URL[]{jar.toUri().toURL()},TraceVanillaLavaFurnace.class.getClassLoader());this.jar=jar;}
        public Class<?> loadClass(String name)throws ClassNotFoundException{
            if(name.equals("net.minecraft.src.GuiFurnace")){Class<?> c=findLoadedClass(name);return c==null?findClass(name):c;}
            return super.loadClass(name);
        }
        protected Class<?> findClass(String name)throws ClassNotFoundException{
            try(JarFile file=new JarFile(jar.toFile())){
                ClassNode c=new ClassNode();new ClassReader(file.getInputStream(file.getJarEntry(name.replace('.','/')+".class"))).accept(c,0);
                for(MethodNode m:c.methods)for(AbstractInsnNode n:m.instructions.toArray())if(n instanceof MethodInsnNode){
                    MethodInsnNode call=(MethodInsnNode)n;
                    if(call.owner.equals("org/lwjgl/opengl/GL11")){call.owner="TraceVanillaLavaFurnace$Capture";}
                    else if(call.name.equals("drawTexturedModalRect")&&call.desc.equals("(IIIIII)V")){
                        call.owner="TraceVanillaLavaFurnace$Capture";call.name="rect";call.desc="(Ljava/lang/Object;IIIIII)V";call.setOpcode(Opcodes.INVOKESTATIC);call.itf=false;
                    }
                }
                ClassWriter w=new ClassWriter(ClassWriter.COMPUTE_MAXS);c.accept(w);byte[] b=w.toByteArray();return defineClass(name,b,0,b.length);
            }catch(Exception e){throw new ClassNotFoundException(name,e);}
        }
    }
    public static void main(String[] args)throws Exception{
        StringBuilder hash=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
        Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);TraceVanillaVisualEffects.unsafe=(Unsafe)u.get(null);Class.forName("net.minecraft.src.Block");
        List<String> lava=new ArrayList<>();
        for(boolean flow:new boolean[]{false,true})for(int sample=0;sample<4;sample++){
            TextureFX fx=flow?new TextureLavaFlowFX():new TextureLavaFX();
            String[] names=flow?new String[]{"field_1143_g","field_1141_i","field_1140_j"}:new String[]{"field_1147_g","field_1145_i","field_1144_j"};
            int initialTick=sample*2;if(flow)field(fx.getClass(),"field_1139_k").setInt(fx,initialTick);
            for(int a=0;a<3;a++){float[] values=(float[])field(fx.getClass(),names[a]).get(fx);for(int i=0;i<256;i++)values[i]=a==0?((i*17+sample*31)%101)/100F:a==1?((i*13+sample*7)%31)/100F:((i+sample)%5-2)*0.1F;}
            fx.onTick();List<Integer> pixels=new ArrayList<>();for(byte b:fx.imageData)pixels.add(b&255);
            lava.add("{\"flow\":"+flow+",\"sample\":"+sample+",\"tick\":"+initialTick+",\"pixels\":"+pixels+"}");
        }
        WorldProbe world=(WorldProbe)alloc(WorldProbe.class);world.multiplayerWorld=true;
        HurtProbe player=(HurtProbe)alloc(HurtProbe.class);player.worldObj=world;player.inventory=new InventoryPlayer(player);
        List<String> furnace=new ArrayList<>();TileEntityFurnace tile=new TileEntityFurnace();
        ContainerFurnace container=new ContainerFurnace(player.inventory,tile);List<String> slots=new ArrayList<>();
        for(Object o:container.slots){Slot s=(Slot)o;slots.add("["+s.xDisplayPosition+","+s.yDisplayPosition+"]");}
        List<String> accepts=new ArrayList<>(),shifts=new ArrayList<>();
        for(int slot=0;slot<3;slot++)for(int item:new int[]{1,53,261,263,264,327})accepts.add("["+slot+","+item+","+((Slot)container.slots.get(slot)).isItemValid(new ItemStack(item,1,0))+"]");
        for(int index:new int[]{0,1,2,3,30}){
            for(Object o:container.slots)((Slot)o).putStack(null);
            ((Slot)container.slots.get(index)).putStack(new ItemStack(264,5,0));
            container.getStackInSlot(index);List<Integer> counts=new ArrayList<>();
            for(Object o:container.slots){ItemStack stack=((Slot)o).getStack();counts.add(stack==null?0:stack.stackSize);}
            shifts.add("{\"slot\":"+index+",\"counts\":"+counts+"}");
        }
        try(Loader loader=new Loader(Paths.get(args[1]))){
            Class<?> gui=loader.loadClass("net.minecraft.src.GuiFurnace");Object screen=alloc(gui);
            TraceVanillaVisualEffects.McProbe mc=(TraceVanillaVisualEffects.McProbe)alloc(TraceVanillaVisualEffects.McProbe.class);mc.renderEngine=(Engine)alloc(Engine.class);
            for(String name:new String[]{"width","height","xSize","ySize"})field(gui,name).setInt(screen,name.equals("width")?320:name.equals("height")?240:name.equals("xSize")?176:166);
            field(gui,"mc").set(screen,mc);field(gui,"furnaceInventory").set(screen,tile);
            Method draw=gui.getDeclaredMethod("drawGuiContainerBackgroundLayer",float.class);draw.setAccessible(true);
            for(int[] values:new int[][]{{0,0,0},{100,100,200},{199,1,0},{200,200,200}}){
                tile.furnaceCookTime=values[0];tile.furnaceBurnTime=values[1];tile.currentItemBurnTime=values[2];rects.clear();draw.invoke(screen,0F);
                furnace.add("{\"progress\":"+Arrays.toString(values)+",\"rects\":["+String.join(",",rects)+"]}");
            }
        }
        List<String> activation=new ArrayList<>();
        for(int id:new int[]{64,71,96})for(int meta:new int[]{0,4,8,12})for(boolean left:new boolean[]{false,true}){
            world.id=id;world.meta=meta;sounds.clear();
            if(left)Block.blocksList[id].onBlockClicked(world,8,10,8,null);else Block.blocksList[id].blockActivated(world,8,10,8,null);
            activation.add("{\"id\":"+id+",\"meta\":"+meta+",\"left\":"+left+",\"effects\":["+String.join(",",sounds)+"]}");
        }
        List<String> hurt=new ArrayList<>();
        for(byte status:new byte[]{2,3}){field(Entity.class,"rand").set(player,new Random(173));sounds.clear();player.handleHealthUpdate(status);hurt.add("{\"status\":"+status+",\"sounds\":["+String.join(",",sounds)+"]}");}
        String json="{\"client_sha1\":\""+hash+"\",\"lava\":["+String.join(",",lava)+"],\"furnace\":["+String.join(",",furnace)+"],\"slots\":["+String.join(",",slots)+"],\"accepts\":["+String.join(",",accepts)+"],\"shifts\":["+String.join(",",shifts)+"],\"activation\":["+String.join(",",activation)+"],\"hurt\":["+String.join(",",hurt)+"]}\n";
        Files.write(Paths.get(args[2]),json.getBytes("UTF-8"));
    }
}
