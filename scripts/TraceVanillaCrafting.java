// Executes the original matcher on supplied grids. Input/output are numeric facts only.
import java.lang.reflect.*;
import java.nio.file.*;
import java.security.MessageDigest;
import java.util.*;

public final class TraceVanillaCrafting {
    public static void main(String[] args) throws Exception {
        StringBuilder hex = new StringBuilder();
        for (byte value : MessageDigest.getInstance("SHA-1").digest(Files.readAllBytes(Path.of(args[0])))) hex.append(String.format("%02x", value & 255));
        String hash = hex.toString();
        if (!hash.equals("43db9b498cb67058d2e12d394e6507722e71bb45"))
            throw new IllegalArgumentException("Expected the original vanilla b1.7.3 client");
        java.io.PrintStream output = System.out;
        System.setOut(System.err);
        Class.forName("uu"); // Beta bootstraps blocks before CraftingManager.
        Class<?> stack = Class.forName("iz"), grid = Class.forName("mq"), manager = Class.forName("hk");
        Constructor<?> makeStack = stack.getConstructor(int.class, int.class, int.class);
        Constructor<?> makeGrid = grid.getConstructor(Class.forName("dw"), int.class, int.class);
        Field contents = grid.getDeclaredField("a"); contents.setAccessible(true);
        // Registry startup messages are not trace rows.
        Object matcher = manager.getMethod("a").invoke(null);
        System.setOut(output);
        for (String line : Files.readAllLines(Path.of(args[1]))) {
            String[] row = line.split("\\t"), cells = row[2].split(";", -1);
            int size = Integer.parseInt(row[1]);
            Object inventory = makeGrid.newInstance(null, size, size);
            Object slots = contents.get(inventory);
            if (cells.length != size * size) throw new IllegalArgumentException("Invalid grid");
            for (int i = 0; i < cells.length; i++) if (!cells[i].equals("-")) {
                int[] parts = Arrays.stream(cells[i].split(":")).mapToInt(Integer::parseInt).toArray();
                Array.set(slots, i, makeStack.newInstance(parts[0], parts[1], parts[2]));
            }
            Object result = manager.getMethod("a", grid).invoke(matcher, inventory);
            String value = result == null ? "-" : stack.getField("c").getInt(result) + ":" + stack.getField("a").getInt(result) + ":" + stack.getMethod("i").invoke(result);
            System.out.println(line + "\t" + value);
        }
    }
}
