// Extract numeric game data from a user-supplied Beta client. No game code/assets are copied.
// javac -d .local/reference scripts/ExportBetaReference.java
// java -cp .local/reference:<client.jar>:<libraries> ExportBetaReference <mappings.tiny> <output.json>
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;

public class ExportBetaReference {
    static Map<String,String> classes = new HashMap<>(), members = new HashMap<>();
    static String owner;
    static Class<?> cls(String name) throws Exception { return Class.forName(classes.getOrDefault(name, "net.minecraft.src." + name)); }
    static Field field(Class<?> type, String name) throws Exception {
        for (Class<?> c=type;c!=null;c=c.getSuperclass()) {
            try { Field f=c.getDeclaredField(members.getOrDefault(c.getName()+"/"+name,name)); f.setAccessible(true); return f; }
            catch (NoSuchFieldException e) {}
        }
        throw new NoSuchFieldException(type+"/"+name);
    }
    static Object get(Object obj,String name) throws Exception { return field(obj instanceof Class?(Class<?>)obj:obj.getClass(),name).get(obj instanceof Class?null:obj); }
    static Object call(Object obj,String name,Object... args) throws Exception {
        Class<?> type=obj instanceof Class?(Class<?>)obj:obj.getClass();
        for(Class<?> c=type;c!=null;c=c.getSuperclass()) {
            String mapped=members.getOrDefault(c.getName()+"/"+name,name);
            for(Method m:c.getDeclaredMethods()) if(m.getName().equals(mapped)&&m.getParameterCount()==args.length) {
                try { m.setAccessible(true); return m.invoke(obj instanceof Class?null:obj,args); } catch(IllegalArgumentException e) {}
            }
        }
        throw new NoSuchMethodException(type+"/"+name);
    }
    static Map<String,Object> map(Object... args) { Map<String,Object> m=new LinkedHashMap<>();for(int i=0;i<args.length;i+=2)m.put((String)args[i],args[i+1]);return m; }
    static Object stack(Object s) throws Exception { return s==null?null:map("id",get(s,"itemID"),"count",get(s,"stackSize"),"damage",call(s,"getItemDamage")); }
    static String json(Object o) {
        if(o==null)return "null";
        if(o instanceof String)return "\""+((String)o).replace("\\","\\\\").replace("\"","\\\"").replace("\n","\\n")+"\"";
        if(o instanceof Map) { List<String>a=new ArrayList<>();((Map<?,?>)o).forEach((k,v)->a.add(json(k.toString())+":"+json(v)));return "{"+String.join(",",a)+"}"; }
        if(o instanceof Iterable) {List<String>a=new ArrayList<>();for(Object v:(Iterable<?>)o)a.add(json(v));return "["+String.join(",",a)+"]";}
        if(o.getClass().isArray()) {List<Object>a=new ArrayList<>();for(int i=0;i<Array.getLength(o);i++)a.add(Array.get(o,i));return json(a);}
        return o.toString();
    }
    public static void main(String[] args) throws Exception {
        // Detect obfuscated classes; mappings are Tiny v2 named/client/server.
        boolean obfuscated;try {Class.forName("net.minecraft.src.Block");obfuscated=false;}catch(ClassNotFoundException e){obfuscated=true;}
        if(obfuscated)for(String line:Files.readAllLines(Path.of(args[0]))) {
            String[] p=line.split("\t",-1);
            if(p[0].equals("c")) {owner=p[2].replace('/','.');classes.put(p[1].substring(p[1].lastIndexOf('/')+1),owner);}
            else if(p.length>4&&(p[1].equals("f")||p[1].equals("m")))members.put(owner+"/"+p[3],p[4]);
        }
        Class<?> b=cls("Block"),it=cls("Item"),st=cls("ItemStack");
        Object[] blocks=(Object[])get(b,"blocksList"),items=(Object[])get(it,"itemsList");
        List<Object> bs=new ArrayList<>(),is=new ArrayList<>(),tools=new ArrayList<>(),recipes=new ArrayList<>(),smelts=new ArrayList<>();
        Map<Object,String> names=new IdentityHashMap<>();
        for(Class<?> c:List.of(b,it))for(Field f:c.getDeclaredFields())if(Modifier.isStatic(f.getModifiers())&&c.isAssignableFrom(f.getType())){f.setAccessible(true);String n=f.getName();if(obfuscated)for(var e:members.entrySet())if(e.getKey().startsWith(c.getName()+"/")&&e.getValue().equals(n)){n=e.getKey().substring(e.getKey().indexOf('/')+1);break;}names.put(f.get(null),n);}
        for(int id=0;id<blocks.length;id++)if(blocks[id]!=null) {
            Object v=blocks[id],mat=get(v,"blockMaterial"),sound=get(v,"stepSound");
            final int blockId=id; final int[] metadata={0};
            Class<?> access=cls("IBlockAccess");
            Object proxy=Proxy.newProxyInstance(access.getClassLoader(),new Class<?>[]{access},(obj,m,a)->{
                String n=m.getName();String prefix=access.getName()+"/";
                for(var e:members.entrySet())if(e.getKey().startsWith(prefix)&&e.getValue().equals(n)){n=e.getKey().substring(prefix.length());break;}
                if(n.equals("getBlockMetadata"))return metadata[0];
                if(n.equals("getBlockId"))return blockId;
                if(n.equals("getBlockMaterial"))return mat;
                if(m.getReturnType()==boolean.class)return true;
                if(m.getReturnType()==int.class)return 0;
                if(m.getReturnType()==float.class)return 1.0f;
                return null;
            });
            List<Object> bounds=new ArrayList<>();
            for(int meta=0;meta<16;meta++){metadata[0]=meta;call(v,"setBlockBoundsBasedOnState",proxy,0,0,0);bounds.add(List.of(get(v,"minX"),get(v,"minY"),get(v,"minZ"),get(v,"maxX"),get(v,"maxY"),get(v,"maxZ")));}
            List<Object> textures=new ArrayList<>();
            for(int meta=0;meta<16;meta++){List<Object> sides=new ArrayList<>();for(int side=0;side<6;side++){try{sides.add(call(v,"getBlockTextureFromSideAndMetadata",side,meta));}catch(InvocationTargetException e){sides.add(null);}}textures.add(sides);}
            List<Object> pickable=new ArrayList<>();for(int meta=0;meta<16;meta++)pickable.add(call(v,"canCollideCheck",meta,false));
            bs.add(map("pickable",pickable,"textures",textures,"bounds",bounds,"opaque",call(v,"isOpaqueCube"),"solid",call(mat,"isSolid"),"id",id,"name",names.get(v),"hardness",get(v,"blockHardness"),"resistance",get(v,"blockResistance"),"harvest_by_hand",call(mat,"getIsHarvestable"),"sound",call(sound,"func_1145_d"),"sound_volume",call(sound,"getVolume"),"sound_pitch",call(sound,"getPitch"),"metadata_values",java.util.stream.IntStream.range(0,16).boxed().collect(java.util.stream.Collectors.toList())));
        }
        for(int id=0;id<items.length;id++)if(items[id]!=null) {
            Object v=items[id];int max=((Number)call(v,"getMaxDamage")).intValue();
            is.add(map("id",id,"name",names.getOrDefault(v,id<blocks.length?names.get(blocks[id]):"item_"+id),"max_stack",call(v,"getItemStackLimit"),"max_damage",max));
            if(max>0) {
                Object s=st.getConstructor(int.class,int.class,int.class).newInstance(id,1,0);List<Object> speeds=new ArrayList<>();
                for(int bid=0;bid<blocks.length;bid++)if(blocks[bid]!=null)speeds.add(map("block",bid,"speed",call(v,"getStrVsBlock",s,blocks[bid]),"harvest",call(v,"canHarvestBlock",blocks[bid])));
                tools.add(map("id",id,"blocks",speeds));
            }
        }
        Object cm=call(cls("CraftingManager"),"getInstance");
        for(Object r:(List<?>)call(cm,"getRecipeList")) {
            boolean shaped=r.getClass()==cls("ShapedRecipes");Object ingredients=get(r,shaped?"recipeItems":"recipeItems");List<Object> ins=new ArrayList<>();
            if(ingredients instanceof Iterable)for(Object s:(Iterable<?>)ingredients)ins.add(stack(s));else for(Object s:(Object[])ingredients)ins.add(stack(s));
            recipes.add(map("kind",shaped?"shaped":"shapeless","width",shaped?get(r,"recipeWidth"):0,"height",shaped?get(r,"recipeHeight"):0,"ingredients",ins,"output",stack(get(r,"recipeOutput"))));
        }
        Object fr=call(cls("FurnaceRecipes"),"smelting");for(var e:((Map<?,?>)call(fr,"getSmeltingList")).entrySet())smelts.add(map("input",e.getKey(),"output",stack(e.getValue())));
        Object result=map("version","b1.7.3","blocks",bs,"items",is,"tools",tools,"recipes",recipes,"smelting",smelts);
        Files.writeString(Path.of(args[1]),json(result)+"\n");System.err.println(bs.size()+" blocks, "+is.size()+" items, "+recipes.size()+" recipes, "+smelts.size()+" smelting recipes");
    }
}
