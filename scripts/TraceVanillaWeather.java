// Numeric reference extracted from RetroMCP EntityRenderer.renderRainSnow.
// Uses Java Random.nextGaussian (including its cached second sample).
import java.util.*;
import java.nio.file.*;
public class TraceVanillaWeather {
    public static void main(String[] args)throws Exception {
        StringBuilder csv=new StringBuilder("snow,x,z,tick,partial,u,scroll,v\n");
        for(boolean snow:new boolean[]{false,true})for(int x:new int[]{-17,0,8})for(int tick:new int[]{0,31,511,512,12345})for(float partial:new float[]{0F,0.5F,0.99F}) {
            int z=x+3;Random r=new Random((long)(x*x*3121+x*45238971+z*z*418711+z*13761));
            float u=0,v=0,scroll;
            if(snow) {
                float age=(float)tick+partial;
                scroll=((float)(tick&511)+partial)/512F;
                u=r.nextFloat()+age*0.01F*(float)r.nextGaussian();
                v=r.nextFloat()+age*(float)r.nextGaussian()*0.001F;
            } else {scroll=((float)((tick+x*x*3121+x*45238971+z*z*418711+z*13761)&31)+partial)/32F*(3F+r.nextFloat());}
            csv.append(snow+","+x+","+z+","+tick+","+partial+","+u+","+scroll+","+v+"\n");
        }
        Files.writeString(Path.of(args[0]),csv.toString());
    }
}
