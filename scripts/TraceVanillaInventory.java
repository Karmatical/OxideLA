// Execute Beta item naming and Container click logic using the RetroMCP classes.
import java.nio.file.*;
import java.security.*;
import java.lang.reflect.*;
import java.util.*;
import net.minecraft.src.*;
import sun.misc.Unsafe;

public class TraceVanillaInventory {
    public static class Player extends TraceVanillaLavaFurnace.HurtProbe {
        public void dropPlayerItem(ItemStack stack) {}
    }
    static String quote(String value){return "\""+value.replace("\\","\\\\").replace("\"","\\\"").replace("\n","\\n").replace("\r","\\r")+"\"";}
    static String stack(ItemStack s){return s==null?"null":"["+s.itemID+","+s.stackSize+","+s.getItemDamage()+"]";}
    static ItemStack item(int[] v){return v==null?null:new ItemStack(v[0],v[1],v[2]);}
    public static void main(String[] args)throws Exception{
        StringBuilder hash=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Paths.get(args[0]))))hash.append(String.format("%02x",b&255));
        if(!hash.toString().equals("43db9b498cb67058d2e12d394e6507722e71bb45"))throw new IllegalArgumentException("Wrong client");
        Field u=Unsafe.class.getDeclaredField("theUnsafe");u.setAccessible(true);TraceVanillaVisualEffects.unsafe=(Unsafe)u.get(null);Class.forName("net.minecraft.src.Block");
        List<String> names=new ArrayList<>();
        for(int id=1;id<Item.itemsList.length;id++)if(Item.itemsList[id]!=null){
            Item item=Item.itemsList[id];List<String> labels=new ArrayList<>();
            for(int damage=0;damage<(item.getHasSubtypes()?16:1);damage++){
                String name="";try{name=StringTranslate.getInstance().translateNamedKey(new ItemStack(id,1,damage).getItemName()).trim();}catch(RuntimeException ignored){}
                labels.add(quote(name));
            }
            names.add("{\"id\":"+id+",\"subtypes\":"+item.getHasSubtypes()+",\"names\":["+String.join(",",labels)+"]}");
        }
        // Sequences contain [slot,mouse button,shift]. Initial slots 0 and 1
        // exercise exact return stacks as well as cursor/slot predictions.
        Object[][] scenes={
            {"split-odd",new int[]{1,7,0},null,null,new int[][]{{0,1,0},{1,1,0},{2,1,0}}},
            {"place-merge-limit",new int[]{1,63,0},null,new int[]{1,10,0},new int[][]{{0,0,0},{1,1,0},{2,0,0}}},
            {"swap",new int[]{1,5,0},null,new int[]{264,3,0},new int[][]{{0,1,0},{1,0,0}}},
            {"subtypes",new int[]{35,5,14},null,new int[]{35,3,3},new int[][]{{0,0,0},{1,1,0}}},
            {"damage-not-subtype",new int[]{1,5,1},null,new int[]{1,3,2},new int[][]{{0,0,0}}},
            {"tools",new int[]{256,1,10},null,new int[]{256,1,20},new int[][]{{0,0,0}}},
            {"outside",null,null,new int[]{1,7,0},new int[][]{{-999,1,0},{-999,0,0}}},
            {"chest-shift",new int[]{1,32,0},null,null,new int[][]{{0,0,1},{62,0,1}}},
            {"chest-full-shift",new int[]{1,32,0},null,null,new int[][]{{0,0,1}},0,new int[]{0,1},true},
            {"armor",null,null,new int[]{310,1,0},new int[][]{{5,0,0},{5,1,0},{6,0,0}},4,new int[]{9,10}},
            {"pumpkin",null,null,new int[]{86,1,0},new int[][]{{5,0,0},{5,0,0}},4,new int[]{9,10}},
            {"crafting",new int[]{17,2,0},null,null,new int[][]{{0,0,0},{9,0,0},{1,1,0}},4,new int[]{1,2}},
            {"dispenser-shift",new int[]{1,32,0},null,null,new int[][]{{0,0,1}},3,new int[]{0,1}}
        };
        List<String> cases=new ArrayList<>();
        for(Object[] scene:scenes){
            Player p=(Player)TraceVanillaVisualEffects.alloc(Player.class);p.inventory=new InventoryPlayer(p);
            p.worldObj=(World)TraceVanillaVisualEffects.alloc(TraceVanillaLavaFurnace.WorldProbe.class);
            int kind=scene.length>5?(Integer)scene[5]:0;int[] indices=scene.length>6?(int[])scene[6]:new int[]{0,1};
            boolean fill=scene.length>7&&(Boolean)scene[7];
            Container c=kind==4?new ContainerPlayer(p.inventory,true):kind==3?new ContainerDispenser(p.inventory,new TileEntityDispenser()):new ContainerChest(p.inventory,new InventoryBasic("Chest",27));p.craftingInventory=c;
            ((Slot)c.slots.get(indices[0])).putStack(item((int[])scene[1]));((Slot)c.slots.get(indices[1])).putStack(item((int[])scene[2]));p.inventory.setItemStack(item((int[])scene[3]));
            if(fill)for(int i=27;i<63;i++)((Slot)c.slots.get(i)).putStack(new ItemStack(1,64,0));
            List<String> states=new ArrayList<>();
            for(int[] click:(int[][])scene[4]){
                ItemStack result=c.func_27280_a(click[0],click[1],click[2]!=0,p);List<String> slots=new ArrayList<>();
                for(Object o:c.slots)slots.add(stack(((Slot)o).getStack()));
                states.add("{\"click\":"+Arrays.toString(click)+",\"result\":"+stack(result)+",\"cursor\":"+stack(p.inventory.getItemStack())+",\"slots\":["+String.join(",",slots)+"]}");
            }
            cases.add("{\"name\":"+quote((String)scene[0])+",\"kind\":"+kind+",\"indices\":"+Arrays.toString(indices)+",\"fill_player\":"+fill+",\"initial\":["+stack(item((int[])scene[1]))+","+stack(item((int[])scene[2]))+"],\"cursor\":"+stack(item((int[])scene[3]))+",\"states\":["+String.join(",",states)+"]}");
        }
        String json="{\"client_sha1\":\""+hash+"\",\"items\":["+String.join(",",names)+"],\"cases\":["+String.join(",",cases)+"]}\n";
        Files.write(Paths.get(args[1]),json.getBytes("UTF-8"));
    }
}
