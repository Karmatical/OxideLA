// Executes original RetroMCP resource routing, SoundPool and mining controller.
import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.security.*;
import java.util.*;
import net.minecraft.client.Minecraft;
import net.minecraft.src.*;
import sun.misc.Unsafe;

public class TraceVanillaBlockAudio {
    static Unsafe unsafe;
    static int tick;
    static List<String> events;
    static Field field(Class<?> type, String name) throws Exception {
        for (Class<?> c=type;c!=null;c=c.getSuperclass()) try {
            Field f=c.getDeclaredField(name); f.setAccessible(true); return f;
        } catch(NoSuchFieldException ignored) {}
        throw new NoSuchFieldException(name);
    }
    static <T> T alloc(Class<T> c) throws Exception { return c.cast(unsafe.allocateInstance(c)); }
    static String quote(String s) { return "\""+s.replace("\\", "/")+"\""; }
    public static class Game extends Minecraft {
        public Game() { super(null,null,null,1,1,false); }
        public void displayUnexpectedThrowable(UnexpectedThrowable error) {}
    }
    public static class Audio extends SoundManager {
        public void playSound(String name,float x,float y,float z,float volume,float pitch) {
            events.add("{\"tick\":"+tick+",\"sound\":"+quote(name)+",\"volume\":"+volume+",\"pitch\":"+pitch+"}");
        }
    }
    public static class Network extends NetClientHandler {
        public Network() throws Exception { super(null,null,0); }
        public void addToSendQueue(Packet packet) {
            if (packet instanceof Packet14BlockDig)
                events.add("{\"tick\":"+tick+",\"dig\":"+((Packet14BlockDig)packet).status+"}");
        }
    }
    public static class Player extends EntityPlayerSP {
        public Player() { super(null,null,null,0); }
        public boolean isInsideOfMaterial(Material material) { return false; }
        public void addStat(StatBase stat,int amount) {}
    }
    public static class ProbeWorld extends World {
        int id;
        public ProbeWorld() { super((World)null,(WorldProvider)null); }
        public int getBlockId(int x,int y,int z) { return id; }
        public int getBlockMetadata(int x,int y,int z) { return 0; }
        public boolean setBlockWithNotify(int x,int y,int z,int value) { id=value; return false; }
        public void func_28106_e(int effect,int x,int y,int z,int data) {
            // Route the actual effect's sound through a capture RenderGlobal.
            renderer.func_28136_a(null,effect,x,y,z,data);
        }
    }
    static RenderGlobal renderer;
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0])))) hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Wrong client");
        Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);unsafe=(Unsafe)u.get(null);
        Minecraft mc=alloc(Game.class); mc.sndManager=new Audio();
        // Execute installResource: later-version folders must never enter Beta pools.
        for(String folder:new String[]{"newsound","sound","sounds","sound3"})
            for(String group:new String[]{"gravel","wood","grass"})
                for(int i=1;i<=4;i++) {
                    String relative="step/"+group+i+".ogg";
                    mc.installResource(folder+"/"+relative,new File(folder+"/"+relative));
                }
        SoundPool pool=(SoundPool)field(SoundManager.class,"soundPoolSounds").get(mc.sndManager);
        Map<?,?> groups=(Map<?,?>)field(SoundPool.class,"nameToSoundPoolEntriesMapping").get(pool);
        List<String> selections=new ArrayList<>();
        for(String group:new String[]{"step.gravel","step.wood","step.grass"}) {
            field(SoundPool.class,"rand").set(pool,new Random(173));
            List<String> sequence=new ArrayList<>();
            for(int i=0;i<24;i++) sequence.add(quote(Paths.get("").toAbsolutePath().relativize(Paths.get(pool.getRandomSoundFromSoundPool(group).soundUrl.toURI())).toString()));
            selections.add("{\"name\":"+quote(group)+",\"size\":"+((List<?>)groups.get(group)).size()+",\"sequence\":["+String.join(",",sequence)+"]}");
        }
        renderer=alloc(RenderGlobal.class); field(RenderGlobal.class,"mc").set(renderer,mc);
        // RenderGlobal's destroy particles are outside this sound-only probe.
        mc.effectRenderer=alloc(Particles.class);
        List<String> mining=new ArrayList<>();
        for(int id:new int[]{3,17,18}) for(int tool:new int[]{0,277,279,359}) {
            ProbeWorld world=alloc(ProbeWorld.class); world.id=id; world.multiplayerWorld=true;
            Player player=alloc(Player.class);player.worldObj=world;player.onGround=true;player.inventory=new InventoryPlayer(player);
            if(tool!=0) player.inventory.mainInventory[0]=new ItemStack(tool,1,0);
            mc.theWorld=world;mc.thePlayer=player;
            field(RenderGlobal.class,"worldObj").set(renderer,world);
            PlayerControllerMP controller=new PlayerControllerMP(mc,alloc(Network.class));
            events=new ArrayList<>(); tick=0;
            controller.clickBlock(8,10,8,1);
            while(world.id!=0 && tick<200) { controller.sendBlockRemoving(8,10,8,1);tick++; }
            mining.add("{\"id\":"+id+",\"tool\":"+tool+",\"events\":["+String.join(",",events)+"]}");
        }
        String out="{\"groups\":["+String.join(",",selections)+"],\"mining\":["+String.join(",",mining)+"]}\n";
        Files.write(Paths.get(args[1]),out.getBytes("UTF-8"));
    }
    public static class Particles extends EffectRenderer {
        public Particles() { super(null,null); }
        public void addBlockDestroyEffects(int x,int y,int z,int id,int meta) {}
    }
}
