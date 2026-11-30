// Execute RetroMCP packet serializers and the original client inventory handler.
// Compile with the existing inventory/visual-effects oracle classes on the classpath.
import java.io.*;
import java.nio.file.*;
import java.nio.file.Path;
import java.lang.reflect.*;
import java.util.*;
import net.minecraft.src.*;
import sun.misc.Unsafe;

public class TraceVanillaNetwork {
    static void packet(DataOutputStream out, Packet packet) throws Exception { Packet.writePacket(packet,out); }
    static Packet103SetSlot slot(int window,int index,ItemStack stack) {
        Packet103SetSlot p=new Packet103SetSlot();p.windowId=window;p.itemSlot=index;p.myItemStack=stack;return p;
    }
    public static void main(String[] args) throws Exception {
        StringBuilder hash=new StringBuilder();
        for(byte b:java.security.MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Path.of(args[0])))) hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45")) throw new IllegalArgumentException("Expected original Beta 1.7.3 client");
        Field f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);
        TraceVanillaVisualEffects.unsafe=(Unsafe)f.get(null);
        Class.forName("net.minecraft.src.Block");
        TraceVanillaInventory.Player player=(TraceVanillaInventory.Player)TraceVanillaVisualEffects.alloc(TraceVanillaInventory.Player.class);
        player.inventory=new InventoryPlayer(player);
        player.worldObj=(World)TraceVanillaVisualEffects.alloc(TraceVanillaLavaFurnace.WorldProbe.class);
        TraceVanillaVisualEffects.McProbe mc=(TraceVanillaVisualEffects.McProbe)TraceVanillaVisualEffects.alloc(TraceVanillaVisualEffects.McProbe.class);
        mc.thePlayer=player;
        NetClientHandler handler=(NetClientHandler)TraceVanillaVisualEffects.alloc(NetClientHandler.class);
        TraceVanillaVisualEffects.field(NetClientHandler.class,"mc").set(handler,mc);
        Path dir=Path.of(args[1]);Files.createDirectories(dir);
        for(int kind:new int[]{1,4}) {
            Container container=kind==4?new ContainerPlayer(player.inventory,true):new ContainerWorkbench(player.inventory,player.worldObj,0,0,0);
            container.windowId=kind==4?0:7;
            player.craftingInventory=container;player.inventorySlots=container;
            player.inventory.setItemStack(null);
            ByteArrayOutputStream wire=new ByteArrayOutputStream();DataOutputStream out=new DataOutputStream(wire);
            Packet103SetSlot ingredient=slot(container.windowId,1,new ItemStack(17,2,0));
            Packet103SetSlot result=slot(container.windowId,0,new ItemStack(264,3,0)); // plugin overrides log -> planks
            Packet103SetSlot other=slot(container.windowId,kind==4?36:37,new ItemStack(1,8,0));
            for(Packet103SetSlot p:new Packet103SetSlot[]{ingredient,result,other}) { packet(out,p);p.processPacket(handler); }
            ItemStack output=container.getSlot(0).getStack();
            if(output==null||output.itemID!=264||output.stackSize!=3) throw new AssertionError("Java lost server result");
            packet(out,new Packet0KeepAlive());Files.write(dir.resolve("custom-craft-"+kind+".bin"),wire.toByteArray());
            ItemStack clicked=container.func_27280_a(0,1,false,player);
            ByteArrayOutputStream expected=new ByteArrayOutputStream();
            packet(new DataOutputStream(expected),new Packet102WindowClick(container.windowId,0,1,false,clicked,(short)1));
            Files.write(dir.resolve("custom-click-"+kind+".bin"),expected.toByteArray());
        }
        try(DataOutputStream out=new DataOutputStream(Files.newOutputStream(dir.resolve("packet-quirks.bin")))) {
            Packet100OpenWindow open=new Packet100OpenWindow();open.windowId=7;open.inventoryType=1;open.windowTitle="Custom\0\ud83d\ude00\ud800";open.slotsCount=9;
            packet(out,open);packet(out,slot(-1,0,new ItemStack(264,3,0)));
            Packet104WindowItems items=new Packet104WindowItems();items.windowId=7;items.itemStack=new ItemStack[46];items.itemStack[0]=new ItemStack(264,3,0);items.itemStack[1]=new ItemStack(17,2,0);packet(out,items);
            packet(out,new Packet106Transaction(7,(short)-32768,false));
            Packet52MultiBlockChange blocks=new Packet52MultiBlockChange();blocks.xPosition=-1;blocks.zPosition=2;blocks.size=32768;blocks.coordinateArray=new short[blocks.size];blocks.typeArray=new byte[blocks.size];blocks.metadataArray=new byte[blocks.size];
            Arrays.fill(blocks.coordinateArray,(short)0x1264);Arrays.fill(blocks.typeArray,(byte)1);blocks.coordinateArray[0]=(short)0x12ff;packet(out,blocks);
            Packet53BlockChange high=new Packet53BlockChange();high.xPosition=8;high.yPosition=255;high.zPosition=9;high.type=1;packet(out,high);
            packet(out,new Packet0KeepAlive());
        }
        System.out.println("Verified Java custom result handling and wrote original packet/click fixtures.");
        // Serialize every registered client-bound packet using its actual Java
        // writer, with valid empty/default fields and mixed metadata values.
        List<Integer> ids=new ArrayList<>();
        Field mappings=Packet.class.getDeclaredField("clientPacketIdList");mappings.setAccessible(true);
        for(Object id:(Set)mappings.get(null)) ids.add((Integer)id);
        Collections.sort(ids);
        List<String> lengths=new ArrayList<>();
        try(DataOutputStream all=new DataOutputStream(Files.newOutputStream(dir.resolve("all-clientbound.bin")))) {
            for(int id:ids) {
                Packet p=Packet.getNewPacket(id);
                for(Class<?> c=p.getClass();c!=Packet.class;c=c.getSuperclass()) for(Field field:c.getDeclaredFields()) {
                    if(Modifier.isStatic(field.getModifiers())) continue;
                    field.setAccessible(true);Class<?> t=field.getType();
                    if(t==String.class) field.set(p,"A");
                    else if(t.isArray()) {
                        Object array=Array.newInstance(t.getComponentType(),t==String[].class?4:0);
                        if(t==String[].class) Arrays.fill((String[])array,"A");
                        field.set(p,array);
                    } else if(List.class.isAssignableFrom(t)) field.set(p,new ArrayList());
                    else if(Set.class.isAssignableFrom(t)) field.set(p,new HashSet());
                    else if(t==DataWatcher.class) {
                        DataWatcher watcher=new DataWatcher();
                        watcher.addObject(0,(byte)1);watcher.addObject(1,(short)1234);
                        watcher.addObject(2,0x11223344);watcher.addObject(3,1.25F);
                        watcher.addObject(4,"metadata");watcher.addObject(5,new ItemStack(264,3,0));
                        watcher.addObject(6,new ChunkCoordinates(1,2,3));field.set(p,watcher);
                    }
                }
                if(p instanceof Packet51MapChunk) {
                    Packet51MapChunk chunk=(Packet51MapChunk)p;chunk.xSize=16;chunk.ySize=128;chunk.zSize=16;
                    ByteArrayOutputStream compressed=new ByteArrayOutputStream();
                    try(java.util.zip.DeflaterOutputStream z=new java.util.zip.DeflaterOutputStream(compressed)) {z.write(new byte[81920]);}
                    chunk.chunk=compressed.toByteArray();
                    Field count=Packet51MapChunk.class.getDeclaredField("chunkSize");count.setAccessible(true);count.setInt(chunk,chunk.chunk.length);
                }
                ByteArrayOutputStream body=new ByteArrayOutputStream();packet(new DataOutputStream(body),p);
                all.write(body.toByteArray());all.writeByte(0);
                lengths.add("["+id+","+body.size()+"]");
            }
        }
        Files.writeString(dir.resolve("all-clientbound.json"),"["+String.join(",",lengths)+"]\n");
        System.out.println("Serialized all "+ids.size()+" registered Java client-bound packet types.");
    }
}
