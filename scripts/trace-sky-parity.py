#!/usr/bin/env python3
"""Execute RetroMCP sky methods with a recording Tessellator (no GL context).

Requires a local RetroMCP Beta 1.7.3 decompile and javac/java on PATH.
This extracts method bodies verbatim; the stubs provide only their environment.
"""
from pathlib import Path
import argparse
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def method(source, signature):
    start = source.index(signature)
    opening = source.index('{', start)
    depth = 1
    end = opening + 1
    while depth:
        depth += (source[end] == '{') - (source[end] == '}')
        end += 1
    return source[start:end]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, default=ROOT / '.local/retromcp/b1.7.3/minecraft/src/net/minecraft/src')
    parser.add_argument('--output', type=Path, default=ROOT / '.local/retromcp/trace/sky/vanilla-sky.json')
    args = parser.parse_args()
    read = lambda name: (args.source / (name + '.java')).read_text()
    work = ROOT / '.local/retromcp/trace/sky'
    work.mkdir(parents=True, exist_ok=True)
    math = read('MathHelper').replace('package net.minecraft.src;', '').replace('public class MathHelper', 'class MathHelper')
    code = '''import java.util.*;
class Tessellator {
    static final Tessellator instance = new Tessellator();
    static final List<double[]> vertices = new ArrayList<>();
    static float shade=1F;
    static final List<double[]> clouds = new ArrayList<>();
    void startDrawingQuads() {} void draw() {}
    void setNormal(float x,float y,float z) {}
    void setColorRGBA_F(float r,float g,float b,float a) {shade=r;}
    void addVertexWithUV(double x,double y,double z,double u,double v) {clouds.add(new double[]{x*GL11.scale,y,z*GL11.scale,u,v,shade});}
    void addVertex(double x,double y,double z) {vertices.add(new double[]{x,y,z});}
}
class Vec3D {
    double xCoord,yCoord,zCoord;
    static Vec3D createVector(double x,double y,double z) {
        Vec3D v=new Vec3D(); v.xCoord=x;v.yCoord=y;v.zCoord=z;return v;
    }
}
class GL11 {
    static final int GL_CULL_FACE=0,GL_TEXTURE_2D=1,GL_BLEND=2,GL_SRC_ALPHA=3,GL_ONE_MINUS_SRC_ALPHA=4;
    static float scale=1F;
    static void glDisable(int n) {} static void glEnable(int n) {}
    static void glBindTexture(int a,int b) {} static void glBlendFunc(int a,int b) {}
    static void glColor4f(float a,float b,float c,float d) {}
    static void glColorMask(boolean a,boolean b,boolean c,boolean d) {}
    static void glScalef(float x,float y,float z) {scale=x;}
}
class EntityRenderer {static int anaglyphField=0;}
class ViewEntity {double lastTickPosY,prevPosX,prevPosZ,posX,posY,posZ;}
class Settings {boolean fancyGraphics,anaglyph;}
class Engine {int getTexture(String name) {return 0;}}
class Provider {boolean isNether=false;float getCloudHeight() {return 108F;}}
class Minecraft {
    TraceSky theWorld;
    Settings gameSettings=new Settings(); ViewEntity renderViewEntity=new ViewEntity();
    Minecraft(TraceSky world) {theWorld=world;}
}
public class TraceSky {
    Provider worldProvider=new Provider();
    TraceSky worldObj=this;Minecraft mc=new Minecraft(this);Engine renderEngine=new Engine();
    int cloudOffsetX=0;
    long time, field_1019_F=0xffffffL; float rain;
    float func_27162_g(float partial) {return rain;}
    float func_27166_f(float partial) {return 0F;}
    float getCelestialAngle(float partial) {return calculateCelestialAngle(time,partial);}
'''
    code += method(read('RenderGlobal'), 'private void renderStars()')
    code += method(read('RenderGlobal'), 'public void renderClouds(')
    code += method(read('RenderGlobal'), 'public void renderCloudsFancy(')
    code += method(read('WorldProvider'), 'public float calculateCelestialAngle(')
    code += method(read('World'), 'public float getStarBrightness(')
    code += method(read('World'), 'public Vec3D func_628_d(')
    code += r'''public static void main(String[] args) {
        TraceSky sky=new TraceSky(); sky.renderStars();
        System.out.print("{\"stars\":[");
        boolean comma=false;
        for(double[] v:Tessellator.vertices) {
            if(comma) System.out.print(","); comma=true;
            System.out.print(Arrays.toString(v));
        }
        System.out.print("],\"lighting\":[");comma=false;
        for(long time=0;time<24000;time+=137) for(float rain:new float[]{0F,0.5F,1F}) {
            sky.time=time;sky.rain=rain;
            Vec3D c=sky.func_628_d(0F);
            if(comma)System.out.print(",");comma=true;
            System.out.print("["+time+","+rain+","+sky.getStarBrightness(0F)*(1F-rain)+","+c.xCoord+","+c.yCoord+","+c.zCoord+"]");
        }
        System.out.print("],\"clouds\":[");comma=false;
        sky.time=6000;sky.rain=0F;
        for(boolean fancy:new boolean[]{false,true}) for(int height:new int[]{64,110,120}) for(int tick:new int[]{0,100}) {
            sky.mc.gameSettings.fancyGraphics=fancy;sky.cloudOffsetX=tick;
            ViewEntity e=sky.mc.renderViewEntity;
            e.posX=e.prevPosX=-17;e.posZ=e.prevPosZ=-9;e.posY=e.lastTickPosY=height;
            Tessellator.clouds.clear();GL11.scale=1F;
            sky.renderClouds(0F);
            int count=Tessellator.clouds.size()/(fancy?2:1);
            if(comma)System.out.print(",");comma=true;
            System.out.print("{\"fancy\":"+fancy+",\"height\":"+height+",\"ticks\":"+tick+",\"count\":"+count+",\"vertices\":[");
            boolean sep=false;
            for(int i=0;i<count;i++) if(i%97==0 || i>=count-4) {
                if(sep)System.out.print(",");sep=true;
                System.out.print("["+i+","+Arrays.toString(Tessellator.clouds.get(i))+"]");
            }
            System.out.print("]}");
        }
        System.out.println("]}");
    }
}
'''
    # All geometry and lighting expressions above come from the local source.
    (work / 'TraceSky.java').write_text(code + math)
    subprocess.run(['javac', '-d', str(work), str(work / 'TraceSky.java')], check=True)
    result = subprocess.check_output(['java', '-cp', str(work), 'TraceSky'])
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(result)
    print(args.output)


if __name__ == '__main__':
    main()
