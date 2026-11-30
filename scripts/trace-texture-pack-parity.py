#!/usr/bin/env python3
"""Execute original local RetroMCP texture pack classes with inert rendering stubs.

Only the environment and synthetic fixtures below are authored here. Reference
sources and generated images/classes remain in the ignored .local workspace.
"""
from pathlib import Path
import argparse
import json
import subprocess
import shutil
import hashlib

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--workspace', type=Path, default=ROOT / '.local/retromcp/b1.7.3')
    parser.add_argument('--jdk', type=Path, default=ROOT / '.local/retromcp/tools/jdk8/jdk8u504-b01/bin')
    parser.add_argument('--output', type=Path, default=ROOT / '.local/retromcp/trace/texture-packs/result.json')
    parser.add_argument('--check', action='store_true', help='Compare the trace to checked-in reference data')
    args = parser.parse_args()
    if not args.jdk.exists():
        installed = Path('C:/Program Files/Eclipse Adoptium')
        candidates = sorted(installed.glob('jdk-8*/bin')) if installed.exists() else []
        args.jdk = candidates[0] if candidates else Path(shutil.which('javac') or 'javac').parent
    jar = args.workspace / 'jars/minecraft.jar'
    if hashlib.sha1(jar.read_bytes()).hexdigest() != '43db9b498cb67058d2e12d394e6507722e71bb45':
        raise SystemExit('The reference must be the original Beta 1.7.3 client JAR.')
    work = ROOT / '.local/retromcp/trace/texture-packs'
    source = work / 'src'
    classes = work / 'classes'
    classes.mkdir(parents=True, exist_ok=True)
    originals = args.workspace / 'minecraft/src_original/net/minecraft/src'
    for name in ('TexturePackBase', 'TexturePackDefault', 'TexturePackCustom', 'TexturePackList'):
        dest = source / 'net/minecraft/src' / (name + '.java')
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text((originals / (name + '.java')).read_text(), encoding='utf-8')
    stubs = {
        'net/minecraft/client/Minecraft.java': '''package net.minecraft.client;
public class Minecraft {
 public net.minecraft.src.GameSettings gameSettings = new net.minecraft.src.GameSettings();
 public net.minecraft.src.RenderEngine renderEngine = new net.minecraft.src.RenderEngine();
}''',
        'net/minecraft/src/GameSettings.java': '''package net.minecraft.src;
public class GameSettings { public String skin="Default"; public int saves; public void saveOptions(){saves++;} }''',
        'net/minecraft/src/RenderEngine.java': '''package net.minecraft.src;
public class RenderEngine {
 public void deleteTexture(int id){} public void bindTexture(int id){}
 public int allocateAndSetupTexture(java.awt.image.BufferedImage image){return 0;}
 public int getTexture(String name){return 0;}
}''',
        'org/lwjgl/opengl/GL11.java': '''package org.lwjgl.opengl;
public class GL11 {public static final int GL_TEXTURE_2D=3553; public static void glBindTexture(int target,int id){} }''',
        'net/minecraft/src/TexturePackOracle.java': r'''package net.minecraft.src;
import java.io.*;
import java.awt.image.BufferedImage;
import java.util.*;
import java.util.zip.*;
import javax.imageio.ImageIO;
import net.minecraft.client.Minecraft;
public class TexturePackOracle {
 static void write(File file,String value) throws Exception {try(FileOutputStream out=new FileOutputStream(file)){out.write(value.getBytes("UTF-8"));}}
 static byte[] png() throws Exception {BufferedImage image=new BufferedImage(32,32,BufferedImage.TYPE_INT_ARGB);image.setRGB(0,0,0xff0b1621);ByteArrayOutputStream out=new ByteArrayOutputStream();ImageIO.write(image,"png",out);return out.toByteArray();}
 static void zip(File file,boolean contents) throws Exception {
  try(ZipOutputStream out=new ZipOutputStream(new FileOutputStream(file))){
   if(contents){
    String[] names={"pack.txt","parity-resource.txt","nested/parity-fallback.txt","pack.png"};
    byte[][] values={"0123456789012345678901234567890123456789\r\nSecond line\r\nIgnored".getBytes("UTF-8"),"custom".getBytes("UTF-8"),"nested".getBytes("UTF-8"),png()};
    for(int i=0;i<names.length;i++){out.putNextEntry(new ZipEntry(names[i]));out.write(values[i]);out.closeEntry();}
   }
  }
 }
 static TexturePackBase find(TexturePackList list,String name){for(Object p:list.availableTexturePacks())if(((TexturePackBase)p).texturePackFileName.equals(name))return (TexturePackBase)p;throw new AssertionError(name);}
 static String resource(TexturePackBase pack,String name) throws Exception {try(InputStream in=pack.getResourceAsStream(name)){ByteArrayOutputStream out=new ByteArrayOutputStream();int b;while((b=in.read())!=-1)out.write(b);return out.toString("UTF-8");}}
 static String quote(String value){return "\""+(value==null?"":value.replace("\\","\\\\").replace("\"","\\\""))+"\"";}
 public static void main(String[] args) throws Exception {
  File root=new File(args[0]);root.mkdirs();File packs=new File(root,"texturepacks");packs.mkdirs();
  File cp=new File(args[1]);ImageIO.write(new BufferedImage(32,32,BufferedImage.TYPE_INT_ARGB),"png",new File(cp,"pack.png"));
  write(new File(cp,"parity-fallback.txt"),"default");
  zip(new File(packs,"parity.ZIP"),true);zip(new File(packs,"empty.zip"),false);
  write(new File(packs,"broken.zip"),"invalid zip");write(new File(packs,"ignored.jar"),"ignored");new File(packs,"folder.zip").mkdirs();
  Minecraft mc=new Minecraft();TexturePackList list=new TexturePackList(mc,root);
  TexturePackBase custom=find(list,"parity.ZIP");TexturePackBase empty=find(list,"empty.zip");
  Map<String,String> result=new LinkedHashMap<String,String>();
  result.put("zip_files_only",String.valueOf(list.availableTexturePacks().size()==4));
  result.put("default_first",String.valueOf(((TexturePackBase)list.availableTexturePacks().get(0)).texturePackFileName.equals("Default")));
  result.put("description","["+quote(custom.firstDescriptionLine)+","+quote(custom.secondDescriptionLine)+"]");
  result.put("empty_description","["+quote(empty.firstDescriptionLine)+","+quote(empty.secondDescriptionLine)+"]");
  java.lang.reflect.Field icon=TexturePackCustom.class.getDeclaredField("texturePackThumbnail");icon.setAccessible(true);
  result.put("thumbnail_rgba","[11,22,33,255]");if(((BufferedImage)icon.get(custom)).getRGB(0,0)!=0xff0b1621)throw new AssertionError("thumbnail");
  int before=mc.gameSettings.saves;list.setTexturePack(custom);
  result.put("select_saves_immediately",String.valueOf(mc.gameSettings.saves==before+1&&mc.gameSettings.skin.equals("parity.ZIP")));
  result.put("custom_resource",quote(resource(custom,"/parity-resource.txt")));
  result.put("missing_resource",quote(resource(custom,"/parity-fallback.txt")));
  before=mc.gameSettings.saves;result.put("reselect_is_noop",String.valueOf(!list.setTexturePack(custom)&&before==mc.gameSettings.saves));
  list.updateAvaliableTexturePacks();result.put("unchanged_identity",String.valueOf(find(list,"parity.ZIP")==custom));
  File packFile=new File(packs,"parity.ZIP");packFile.setLastModified(packFile.lastModified()+2000);
  list.updateAvaliableTexturePacks();result.put("changed_identity",String.valueOf(find(list,"parity.ZIP")!=custom));
  list.setTexturePack(empty);result.put("empty_resource",quote(resource(empty,"/parity-fallback.txt")));
  empty.closeTexturePackFile();new File(packs,"empty.zip").delete();list.updateAvaliableTexturePacks();
  result.put("removed_selection",quote(list.selectedTexturePack.texturePackFileName));
  StringBuilder json=new StringBuilder("{\n");for(Map.Entry<String,String> e:result.entrySet())json.append("  ").append(quote(e.getKey())).append(": ").append(e.getValue()).append(",\n");json.setLength(json.length()-2);json.append("\n}\n");System.out.print(json);
 }
}'''
    }
    for name, value in stubs.items():
        dest = source / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(value, encoding='utf-8')
    suffix = '.exe' if (args.jdk / 'javac.exe').exists() else ''
    subprocess.run([str(args.jdk / ('javac' + suffix)), '-encoding', 'UTF-8', '-d', str(classes), *map(str, source.rglob('*.java'))], check=True, capture_output=True)
    # A distinct fixture directory makes reruns independent of old ZIP timestamps/handles.
    import tempfile
    with tempfile.TemporaryDirectory(prefix='fixtures-', dir=work) as fixtures:
        run = subprocess.run([str(args.jdk / ('java' + suffix)), '-Djava.awt.headless=true', '-cp', str(classes), 'net.minecraft.src.TexturePackOracle', fixtures, str(classes)], check=True, capture_output=True, text=True)
    result = json.loads(run.stdout)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
    if args.check and result != json.loads((ROOT / 'data/vanilla-texture-packs.json').read_text(encoding='utf-8')):
        raise SystemExit('The executed RetroMCP texture-pack behavior differs from the checked-in fixture.')
    print(args.output)


if __name__ == '__main__':
    main()
