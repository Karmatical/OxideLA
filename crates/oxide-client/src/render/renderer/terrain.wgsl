struct Camera {
    view_projection: mat4x4<f32>,
    inverse_view_projection: mat4x4<f32>,
    relative_view_projection: mat4x4<f32>,
    position: vec4<f32>,
    position_low: vec4<f32>,
    viewport: vec4<f32>,
    sky: vec4<f32>,
    fog: vec4<f32>,
    entity_offset: vec4<f32>,
}
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;
@group(0) @binding(3) var skins: texture_2d_array<f32>;
@group(0) @binding(4) var ui_textures: texture_2d_array<f32>;
@group(0) @binding(5) var player_textures: texture_2d_array<f32>;
@group(0) @binding(6) var paintings: texture_2d<f32>;
@group(0) @binding(7) var particles: texture_2d<f32>;
@group(0) @binding(8) var minimap_texture: texture_2d<f32>;
@group(0) @binding(9) var light_table: texture_2d<f32>;
@group(1) @binding(0) var<uniform> sign_origin: vec4<f32>;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv_sd: vec4<f32>,
    @location(1) tint_hurt: vec4<f32>,
    @location(2) lit: vec4<f32>,
    @location(3) fog: vec4<f32>,
    @location(4) prism: vec4<f32>,
    // RenderLiving's colour multiplier: how much white is laid over.
    @location(5) @interpolate(flat) mode_white: vec2<f32>,
    @location(6) @interpolate(flat) tile: u32,
}

// Terrain vertices store light before sky darkening, so a change in darkness
// needs no remesh. A negative shade is -(1 + factor + 4 * sample 3), and the
// tile's upper 24 bits hold samples 0-2 (each block << 4 | sky). The table holds
// the CPU-computed factor * average brightness for every combination of levels.
struct TerrainLight {
    shade: f32,
    tile: u32,
}
fn terrain_light(shade: f32, tile: u32) -> TerrainLight {
    if shade >= 0.0 {return TerrainLight(shade, tile);}
    let code = u32(-shade) - 1u;
    let samples = (tile >> 8u) | ((code >> 2u) << 24u);
    let darkness = u32(camera.entity_offset.w);
    var index = (code & 3u) << 16u;
    // Written out rather than looped: the Adreno 305 GLSL compiler crashes on
    // the loop naga emits for a `for` loop, and on variable shift amounts.
    let sample0 = samples & 255u;
    let sky0 = sample0 & 15u;
    index |= max(sample0 >> 4u, sky0 - min(sky0, darkness));
    let sample1 = (samples >> 8u) & 255u;
    let sky1 = sample1 & 15u;
    index |= max(sample1 >> 4u, sky1 - min(sky1, darkness)) << 4u;
    let sample2 = (samples >> 16u) & 255u;
    let sky2 = sample2 & 15u;
    index |= max(sample2 >> 4u, sky2 - min(sky2, darkness)) << 8u;
    let sample3 = (samples >> 24u) & 255u;
    let sky3 = sample3 & 15u;
    index |= max(sample3 >> 4u, sky3 - min(sky3, darkness)) << 12u;
    // Adreno 305 returns black for texelFetch on this texture, so sample it.
    let lit = textureSampleLevel(light_table, atlas_sampler,
        (vec2<f32>(f32(index & 511u), f32(index >> 9u)) + vec2(0.5)) / 512.0, 0.0).r;
    return TerrainLight(lit, tile & 255u);
}

fn terrain_relative(position: vec3<f32>, position_low: vec3<f32>) -> vec3<f32> {
    // Subtract the rounded high component first, then the small remainder.
    return (position-camera.position.xyz)+(position_low-camera.position_low.xyz);
}

struct WaterDepthVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) mode: f32,
    @location(2) @interpolate(flat) tile: u32,
}

@vertex
fn vs_water_depth(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(3) shade: f32, @location(4) mode: f32, @location(5) packed_tile: u32,
    @location(6) position_low: vec3<f32>) -> WaterDepthVertex {
    // Packed light samples share the atlas selector. Depth needs only the tile.
    let tile = select(packed_tile & 255u, packed_tile, shade >= 0.0);
    let clip = camera.relative_view_projection * vec4(terrain_relative(position, position_low), 1.0);
    return WaterDepthVertex(clip, uv, mode, tile);
}

@vertex
fn vs_terrain(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) packed_mode: f32,
    @location(5) tile: u32, @location(6) position_low: vec3<f32>) -> VertexOut {
    let light = terrain_light(shade, tile);
    return terrain_vertex(position, uv, tint, light.shade, packed_mode, light.tile, position_low);
}

// Packed opaque chunk vertices: chunk-local positions and 8-bit tint with the
// mode in the fourth byte. The integer chunk origin is the
// high position part and the local offset the low part.
@vertex
fn vs_chunk(@location(0) local: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint_mode: vec4<f32>, @location(3) shade: f32, @location(5) tile: u32,
    @location(6) origin: vec4<f32>) -> VertexOut {
    let light = terrain_light(shade, tile);
    let mode = round(tint_mode.a * 255.0);
    return terrain_vertex(origin.xyz, uv, tint_mode.rgb, light.shade, mode,
        light.tile, local);
}

@vertex
fn vs_prism_crack(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) packed_mode: f32,
    @location(5) tile: u32, @location(6) position_low: vec3<f32>) -> VertexOut {
    let light = terrain_light(shade, tile);
    var out = terrain_vertex(position, uv, tint, light.shade, packed_mode, light.tile, position_low);
    // Forward depth has fewer significant bits at distance. Cover its rounding
    // error after the depth restore, in addition to the native polygon offset.
    out.position.z += 0.00000024 * out.position.w;
    return out;
}

fn terrain_vertex(position: vec3<f32>, uv: vec2<f32>, tint: vec3<f32>,
    shade: f32, packed_mode: f32, tile: u32, position_low: vec3<f32>) -> VertexOut {
    var out: VertexOut;
    let white=floor(packed_mode/1024.0);
    let mode=packed_mode-white*1024.0;
    out.mode_white = vec2(mode, white/255.0);
    let relative = terrain_relative(position, position_low);
    out.position = camera.relative_view_projection*vec4(relative,1.0);
    if mode>9.5 && mode<10.5 {
        // RenderGlobal.drawSelectionBox: GL lines stay 2 pixels wide at any distance.
        // Clip both ends to the near plane for the direction; offsets scale with w.
        var a=out.position;
        var b=camera.relative_view_projection*vec4(relative+tint,1.0);
        if a.w<0.01 {a=mix(b,a,(b.w-0.01)/(b.w-a.w));}
        if b.w<0.01 {b=mix(a,b,(a.w-0.01)/(a.w-b.w));}
        let half=camera.viewport.xy*0.5;
        let along=(b.xy/b.w-a.xy/a.w)*half;
        let side=normalize(vec2(-along.y,along.x)+vec2(1e-6,0.0));
        out.position+=vec4(side*uv.x/half*out.position.w,0.0,0.0);
    }
    out.uv_sd = vec4(uv, shade, length(relative));
    out.fog = vec4(relative, 0.0);
    out.tile = tile;
    // Tessellator stores vertex colours in unsigned bytes before interpolation.
    out.lit = vec4(floor(clamp(tint*shade,vec3(0.0),vec3(1.0))*255.0)/255.0, 0.0);
    if (mode-select(0.0,64.0,mode>=64.0))<3.5 || (mode>10.5 && mode<11.5) {out.uv_sd = vec4(out.uv_sd.xy, floor(shade*255.0)/255.0, out.uv_sd.w);}
    out.tint_hurt = vec4(tint, select(-1.0,clamp(tint.r*shade,0.0,1.0),mode>=64.0));
    out.mode_white = vec2(mode-select(0.0,64.0,mode>=64.0), white/255.0);
    return out;
}

@vertex
fn vs_entities(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) packed_mode: f32,
    @location(5) tile: u32) -> VertexOut {
    return entity_vertex(position+camera.entity_offset.xyz, uv, tint, shade, packed_mode, tile);
}

fn entity_vertex(relative: vec3<f32>, uv: vec2<f32>, tint: vec3<f32>,
    shade: f32, packed_mode: f32, tile: u32) -> VertexOut {
    var out: VertexOut;
    let white=floor(packed_mode/1024.0);
    let mode=packed_mode-white*1024.0;
    out.mode_white = vec2(mode, white/255.0);
    out.position=camera.relative_view_projection*vec4(relative,1.0);
    out.uv_sd = vec4(uv, shade, length(relative));
    out.tile = tile;
    out.lit = vec4(floor(clamp(tint*shade,vec3(0.0),vec3(1.0))*255.0)/255.0, 0.0);
    if (mode-select(0.0,64.0,mode>=64.0))<3.5 || (mode>10.5 && mode<11.5) {out.uv_sd = vec4(out.uv_sd.xy, floor(shade*255.0)/255.0, out.uv_sd.w);}
    out.tint_hurt = vec4(tint, select(-1.0,clamp(tint.r*shade,0.0,1.0),mode>=64.0));
    out.mode_white = vec2(mode-select(0.0,64.0,mode>=64.0), white/255.0);
    return out;
}

struct PrismEntityCamera {
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
}
@group(1) @binding(0) var<uniform> prism_entity_camera: PrismEntityCamera;

@vertex
fn vs_prism_entities(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) packed_mode: f32,
    @location(5) tile: u32, @location(6) position_low: vec3<f32>,
    @location(7) prism_tint: vec4<f32>, @location(8) prism_light: vec2<f32>) -> VertexOut {
    let relative = position + camera.entity_offset.xyz + position_low;
    let has_light = prism_tint.a > 0.5;
    var out = entity_vertex(relative, uv, select(tint, prism_tint.rgb, has_light),
        select(shade, 1.0, has_light), packed_mode, tile);
    let view_position = prism_entity_camera.view * vec4(relative, 1.0);
    let clip = prism_entity_camera.projection * view_position;
    out.position = vec4(clip.x, -clip.y, (clip.z + clip.w) * 0.5, clip.w);
    out.prism = vec4(view_position.xyz, select(0.0, prism_light.x, has_light));
    out.lit = vec4(out.lit.xyz, select(1.0, prism_light.y, has_light));
    return out;
}

struct PrismEntityGbuffer {
    @location(0) albedo: vec4<f32>,
    @location(1) material_light: vec4<f32>,
    @location(2) normal: vec4<f32>,
    @location(3) specular: vec4<f32>,
    @location(4) solid_normal: vec4<f32>,
}

@fragment
fn fs_prism_entities(in: VertexOut) -> PrismEntityGbuffer {
    let tangent = dpdx(in.prism.xyz);
    let bitangent = dpdy(in.prism.xyz);
    let normal = normalize(cross(tangent, bitangent));
    let facing = select(-normal, normal, dot(normal, in.prism.xyz) < 0.0);
    let encoded_normal = vec4(facing * 0.5 + 0.5, 1.0);
    var color = surface_color(in);
    if color.a <= 0.1 { discard; }
    if in.tint_hurt.w >= 0.0 {
        color = vec4(mix(color.rgb, vec3(in.tint_hurt.w, 0.0, 0.0), 0.4), color.a);
    }
    color = vec4(mix(color.rgb, vec3(1.0), in.mode_white.y), color.a);
    let block_light = in.prism.w * in.prism.w * in.prism.w;
    return PrismEntityGbuffer(color, vec4(1.0 / 255.0, block_light, in.lit.w, 1.0),
        encoded_normal, vec4(0.0, 0.0, 0.0, 1.0), encoded_normal);
}

@fragment
fn fs_terrain(in: VertexOut) -> @location(0) vec4<f32> {
    var color = surface_color(in);
    if in.tint_hurt.w>=0.0 { color=vec4(mix(color.rgb,vec3(in.tint_hurt.w,0.0,0.0),0.4),color.a); }
    if in.mode_white.y>0.0 { color=vec4(mix(color.rgb,vec3(1.0),in.mode_white.y),color.a); }
    let terrain = any(in.fog.xyz != vec3(0.0));
    let fog = fog_amount(select(in.uv_sd.w, length(in.fog.xyz), terrain));
    return vec4(mix(color.rgb,camera.fog.rgb,fog),color.a);
}

@fragment
fn fs_water_depth(in: WaterDepthVertex) {
    var alpha: f32;
    if in.mode == 19.0 {
        alpha = sample_terrain_atlas(in.uv).a;
    } else if in.mode == 11.0 {
        alpha = sample_water_tile(in.tile, in.uv).a;
    } else {
        // Mode 40 uses a regular tile, including glass and ice.
        alpha = sample_tile(in.tile, in.uv).a;
    }
    if alpha < 0.1 { discard; }
}

@vertex
fn vs_sign_text(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) mode: f32,
    @location(5) tile: u32) -> VertexOut {
    let relative=position+sign_origin.xyz;
    var out: VertexOut;
    out.position=camera.relative_view_projection*vec4(relative,1.0);
    // TileEntityRenderer measures the sign block's center, not each glyph
    // corner. Relocating only some corners stretches triangles across the view.
    let anchor=vec3<f32>(f32(bitcast<i32>(tile<<24u)>>24),
        f32(bitcast<i32>(tile<<16u)>>24),f32(bitcast<i32>(tile<<8u)>>24));
    let sign_center=anchor+vec3(0.5)+sign_origin.xyz;
    if dot(sign_center,sign_center)>=4096.0 {out.position=vec4(0.0,0.0,2.0,1.0);}
    out.uv_sd = vec4(uv, shade, length(relative));
    out.tint_hurt = vec4(tint, -1.0);
    out.mode_white = vec2(mode, out.mode_white.y);
    out.tile = tile;
    out.lit = vec4(clamp(tint*shade,vec3(0.0),vec3(1.0)), 0.0);
    out.tint_hurt = vec4(out.tint_hurt.xyz, -1.0); return out;
}

// A "%blur%" texture: GL_LINEAR over one UI layer.
fn ui_linear(uv: vec2<f32>, layer: i32) -> vec4<f32> {
    let p=clamp(uv,vec2<f32>(0.0),vec2<f32>(1.0))*f32(256u)-0.5;
    let f=fract(p);
    let a=clamp(vec2<i32>(floor(p)),vec2<i32>(0),vec2<i32>(vec2<u32>(256u,256u))-vec2<i32>(1));
    let b=clamp(vec2<i32>(floor(p))+vec2<i32>(1),vec2<i32>(0),vec2<i32>(vec2<u32>(256u,256u))-vec2<i32>(1));
    let top=mix(ui_texel(a,layer),ui_texel(vec2<i32>(b.x,a.y),layer),f.x);
    let bottom=mix(ui_texel(vec2<i32>(a.x,b.y),layer),ui_texel(b,layer),f.x);
    return mix(top,bottom,f.y);
}

fn minimap_texel(source: vec2<f32>, side: i32, filtering: bool, texel_pixels: f32) -> vec4<f32> {
    let side_f = f32(side);
    let pixel = vec2<i32>(floor(source));
    if any(pixel < vec2(0)) || any(pixel >= vec2(side)) {
        return vec4(0.0);
    }
    if !filtering {
        // Adreno 305 returns black for texelFetch on this texture.
        return textureSampleLevel(minimap_texture, atlas_sampler,
            (vec2<f32>(pixel) + vec2(0.5)) / side_f, 0.0);
    }
    // At high zoom, limit the blend across each block boundary to one screen pixel.
    let p = source - 0.5;
    let lo = vec2<i32>(floor(p));
    let a = clamp(lo, vec2(0), vec2(side - 1));
    let b = clamp(lo + 1, vec2(0), vec2(side - 1));
    let weight = clamp((fract(p) - 0.5) * max(1.0, texel_pixels) + 0.5, vec2(0.0), vec2(1.0));
    let top = mix(textureSampleLevel(minimap_texture, atlas_sampler,
            (vec2<f32>(a) + vec2(0.5)) / side_f, 0.0),
        textureSampleLevel(minimap_texture, atlas_sampler,
            (vec2<f32>(vec2<i32>(b.x, a.y)) + vec2(0.5)) / side_f, 0.0), weight.x);
    let bottom = mix(textureSampleLevel(minimap_texture, atlas_sampler,
            (vec2<f32>(vec2<i32>(a.x, b.y)) + vec2(0.5)) / side_f, 0.0),
        textureSampleLevel(minimap_texture, atlas_sampler,
            (vec2<f32>(b) + vec2(0.5)) / side_f, 0.0), weight.x);
    return mix(top, bottom, weight.y);
}

fn minimap_color(in: VertexOut) -> vec4<f32> {
    let local = in.tint_hurt.xy;
    let axis = abs(local);
    let radius = in.tint_hurt.z;
    let round = (in.tile & 1u) != 0u;
    let straight = max(axis.x, axis.y) - radius;
    let chamfer = (axis.x + axis.y - 2.0 * radius + 2.0) * 0.7071068;
    let radial = length(local);
    let distance = select(max(straight, chamfer), radial - radius, round);
    let edge = 1.0 - smoothstep(1.5 - in.uv_sd.z, 1.5 + in.uv_sd.z, distance);
    let inner = 1.0 - smoothstep(-in.uv_sd.z, in.uv_sd.z, distance);
    let terrain = minimap_texel(in.uv_sd.xy, i32(in.tile >> 3u), (in.tile & 2u) != 0u, in.uv_sd.w);
    let opacity = select(1.0, 0.7, (in.tile & 4u) != 0u);
    let background = vec3(0.035, 0.08, 0.10);
    // Light falls from the upper left onto a beveled graphite rim.
    let square_normal = select(vec2(0.0, sign(local.y)), vec2(sign(local.x), 0.0), axis.x > axis.y);
    let diagonal_normal = sign(local) * 0.7071068;
    let corner_normal = select(square_normal, diagonal_normal, chamfer > straight);
    let normal = select(corner_normal, local / max(radial, 0.01), round);
    let light = clamp(0.54 - dot(normal, vec2(0.22, 0.43)), 0.0, 1.0);
    let bevel = smoothstep(0.0, 0.5, distance) * (1.0 - smoothstep(0.9, 1.45, distance));
    let metal = mix(vec3(0.30, 0.38, 0.40), vec3(0.74, 0.82, 0.83), light);
    let frame = mix(vec3(0.11, 0.15, 0.18), metal, bevel);
    let fill = terrain.rgb + background * (1.0 - terrain.a);
    let alpha = mix(edge, opacity, inner);
    let color = mix(frame * edge, fill * opacity, inner) / max(alpha, 0.001);
    return vec4(color, alpha);
}

// Adreno 305 returns black for texelFetch on array textures, so the UI, the
// skins and the sun/moon, cloud and rain layers are read through the sampler
// at the centre of the texel the fetch would have used.
fn ui_texel(pixel: vec2<i32>, layer: i32) -> vec4<f32> {
    // The UI array carries one unused leading layer: sampling layer 0 returns
    // black on the Adreno 305, which left button/slider faces (gui.png) invisible.
    let p = clamp(pixel, vec2<i32>(0), vec2<i32>(255));
    return textureSampleLevel(ui_textures, atlas_sampler,
        (vec2<f32>(p) + vec2(0.5)) / f32(256u), layer + 1, 0.0);
}
fn ui_pixel(uv: vec2<f32>, layer: i32) -> vec4<f32> {
    return ui_texel(vec2<i32>(floor(uv * f32(256u))), layer);
}
fn skin_texel(pixel: vec2<i32>, layer: i32) -> vec4<f32> {
    let p = clamp(pixel, vec2<i32>(0), vec2<i32>(63));
    return textureSampleLevel(skins, atlas_sampler,
        (vec2<f32>(p) + vec2(0.5)) / f32(64u), layer, 0.0);
}
fn player_texel(pixel: vec2<i32>, layer: i32) -> vec4<f32> {
    let p = clamp(pixel, vec2<i32>(0), vec2<i32>(63));
    return textureSampleLevel(player_textures, atlas_sampler,
        (vec2<f32>(p) + vec2(0.5)) / f32(64u), layer, 0.0);
}

fn surface_color(in: VertexOut) -> vec4<f32> {
    // One rounded integer rather than a pair of float bounds per mode: the
    // Adreno 305 compiler allows only about a hundred distinct constants.
    let m = i32(floor(in.mode_white.x + 0.5));
    // Dropped on Adreno 305 to stay under the vertex-constant limit.
    if m == 49 || m == 50 || m == 51 { discard; }
    // Opaque terrain first: nearly every face in a world takes this path.
    if m < 2 {
        // Greedy-merged cube faces span several blocks with UVs 0..size, so
        // the tile repeats once per block. Unit faces stay within 0..1 and clamp.
        let uv = select(in.uv_sd.xy, fract(in.uv_sd.xy), in.uv_sd.xy > vec2(1.0));
        let base = sample_tile(in.tile, uv);
        if base.a < 0.1 { discard; }
        if m == 1 {
            let overlay = sample_tile(38u, uv);
            return vec4(mix(base.rgb * in.uv_sd.z, overlay.rgb * in.lit.xyz, overlay.a), 1.0);
        }
        return vec4(base.rgb * in.lit.xyz, 1.0);
    }
    if m == 53 {
        return minimap_color(in);
    }
    if m == 54 {
        // Test the high bit by shifting: Adreno 305 misreads unsigned literals,
        // and 0x80000000 does not fit its 32-bit signed literal parser.
        let fallback = (in.tile >> 31u) != 0u;
        let layer = i32(in.tile & 0x7fffffffu);
        var skin: vec4<f32>;
        if fallback {
            skin = skin_texel(vec2<i32>(in.uv_sd.xy * vec2<f32>(vec2<u32>(64u,64u))), layer);
        } else {
            skin = player_texel(vec2<i32>(in.uv_sd.xy * 64.0), layer);
        }
        return vec4(skin.rgb, skin.a * in.uv_sd.z);
    }
    var color = vec4(1.0);
    if m == 43 {return vec4(in.tint_hurt.xyz,in.uv_sd.z);
    } else if m == 39 {
        color=ui_pixel(in.uv_sd.xy,14);
        let alpha=color.a*in.uv_sd.z;
        if alpha<0.1 {discard;}
        return vec4(color.rgb,alpha);
    } else if m == 9 {
        let crack=sample_tile(in.tile,in.uv_sd.xy);
        // RenderGlobal uses glColor(1,1,1,.5), alpha test > .1,
        // and GL_DST_COLOR/GL_SRC_COLOR with vertex colours disabled.
        if crack.a*0.5<=0.1 {discard;}
        return vec4(crack.rgb,crack.a*0.5);
    } else if m == 35 {
        color=sample_skin(in.tile,in.uv_sd.xy); if color.a<0.1 {discard;}
        return vec4(color.rgb*in.lit.xyz,color.a);
    } else if m == 36 {
        color=sample_tile(in.tile,in.uv_sd.xy); if color.a<0.1 {discard;}
        return vec4(color.rgb,color.a*in.uv_sd.z);
    } else if m == 37 {
        var uv=in.uv_sd.xy;
        if in.tile==238u {uv=fract(uv);}
        color=sample_tile(in.tile,uv);
        return vec4(color.rgb*in.uv_sd.z,1.0);
    } else if m == 38 {
        color=sample_tile(in.tile,in.uv_sd.xy);
        return vec4(min(color.rgb*in.uv_sd.z+in.tint_hurt.xyz,vec3(1.0)),1.0);
    } else if m == 42 {
        let size=vec2<u32>(256u,256u);
        let pixel=vec2<i32>(floor(fract(in.uv_sd.xy)*vec2<f32>(size)));
        color=textureLoad(atlas,pixel,0);
        return vec4(color.rgb*in.tint_hurt.xyz,1.0);
    } else if m == 41 {
        color=ui_pixel(fract(in.uv_sd.xy),15);
        return vec4(color.rgb*in.tint_hurt.xyz,color.a*in.uv_sd.z);
    } else if m == 40 {
        color=sample_tile(in.tile,in.uv_sd.xy); if color.a<0.1 {discard;}
        return vec4(color.rgb*in.lit.xyz,color.a);
    } else if m == 44 {
        color=player_texel(vec2<i32>(floor(in.uv_sd.xy*64.0)),i32(in.tile)); if color.a<0.1 {discard;}
        return vec4(color.rgb*in.tint_hurt.xyz,color.a);
    } else if m == 45 {
        // armor/power.png, 64x32 in the top of its square layer, repeating as it scrolls.
        let side = 64u;
        color=skin_texel(vec2<i32>(floor(fract(in.uv_sd.xy)*vec2<f32>(f32(side),f32(side/2u)))),i32(in.tile));
        if color.a<0.1 {discard;}
        return vec4(color.rgb*in.tint_hurt.xyz,1.0);
    } else if m == 52 {
        color=ui_pixel(in.uv_sd.xy,23);
        if color.a<0.1 {discard;}
        return vec4(color.rgb*in.tint_hurt.xyz,color.a);
    } else if m == 48 {
        // A UI layer named in the tile field, for the achievement frame and
        // stats slots whose mode numbers would land past the array's end:
        // the Adreno 305 answers an out-of-range layer with the last one,
        // which is the title logo.
        color=textureSampleLevel(ui_textures,atlas_sampler,in.uv_sd.xy,i32(in.tile)+1,0.0);
        if color.a<0.1 {discard;}
        return vec4(color.rgb*in.tint_hurt.xyz*in.uv_sd.z,color.a*in.uv_sd.z);
    } else if m >= 20 && m != 48 {
        // GUI sprites: the dirt background (24), borders, icons and the logo halves.
        // Anything at or past 49 is caught above or by the m>=64 hurt shift.
        color=textureSampleLevel(ui_textures,atlas_sampler,in.uv_sd.xy,m-20+1,0.0);
        if color.a<0.1 {discard;}
        return vec4(color.rgb*in.tint_hurt.xyz*in.uv_sd.z,color.a*in.uv_sd.z);
    } else if m == 11 {
        color=sample_water_tile(in.tile,in.uv_sd.xy);
        // Render's fire sheets use GL_ALPHA_TEST. Transparent texels must not
        // write entity depth or hide the next animated flame layer.
        if color.a<0.1 {discard;}
        return vec4(color.rgb*in.uv_sd.z,color.a);
    } else if m == 12 {
        // Translucent overlay: colour with the vertex shade as alpha.
        return vec4(in.tint_hurt.xyz, in.uv_sd.z);
    } else if m == 10 {
        // Selection box: glColor(0,0,0,.4) on the sides, opaque on the top.
        return vec4(0.0,0.0,0.0,select(0.4,1.0,in.uv_sd.xy.y>0.5));
    } else if m == 8 {
        // Solid fill: the vertex colour with no texture.
        return vec4(in.tint_hurt.xyz*in.uv_sd.z, 1.0);
    } else if m == 13 || (m >= 4 && m <= 7) {
        // Widgets (4-7 map to layer N-4) and the default font (13, layer 3).
        // Shade is 1 for sprites, so applying it only affects the fading font.
        let layer = select(m - 4, 3, m == 13);
        color=textureSampleLevel(ui_textures,atlas_sampler,in.uv_sd.xy,layer+1,0.0);
        if color.a<0.1 { discard; }
        return vec4(color.rgb*in.tint_hurt.xyz*in.uv_sd.z,color.a*in.uv_sd.z);
    } else if m == 3 {
        color=sample_skin(in.tile,in.uv_sd.xy);
        if color.a<0.1 {discard;}
        color=vec4(color.rgb,1.0);
    } else if m == 2 {
        // Beta fills liquid sprites at runtime; raw terrain.png contains placeholders.
        color=vec4(1.0);
    }
    if m < 3 {
        return vec4(color.rgb*in.lit.xyz,color.a);
    }
    return vec4(color.rgb*in.uv_sd.z,color.a);
}

// Chunk faces in modes 0-2 on tiles with no transparent texels: the same
// colour as fs_terrain, without a discard, so tile-based GPUs keep
// hidden-surface removal for them. Packed chunk modes carry no white flash
// or hurt tint.
@fragment
fn fs_chunk_opaque(in: VertexOut) -> @location(0) vec4<f32> {
    let m = i32(floor(in.mode_white.x + 0.5));
    var color = vec4(in.lit.xyz, 1.0);
    if m <= 1 {
        let uv = select(in.uv_sd.xy, fract(in.uv_sd.xy), in.uv_sd.xy > vec2(1.0));
        let base = sample_tile(in.tile, uv).rgb;
        color = vec4(base * in.lit.xyz, 1.0);
        if m >= 1 {
            let overlay = sample_tile(38u, uv);
            color = vec4(mix(base * in.uv_sd.z, overlay.rgb * in.lit.xyz, overlay.a), 1.0);
        }
    }
    let terrain = any(in.fog.xyz != vec3(0.0));
    let fog = fog_amount(select(in.uv_sd.w, length(in.fog.xyz), terrain));
    return vec4(mix(color.rgb, camera.fog.rgb, fog), 1.0);
}

@fragment
fn fs_overlay(in: VertexOut) -> @location(0) vec4<f32> {
    var color = surface_color(in);
    if in.tint_hurt.w>=0.0 { color=vec4(mix(color.rgb,vec3(in.tint_hurt.w,0.0,0.0),0.4),color.a); }
    return color;
}

fn fog_amount(distance: f32) -> f32 {
    if camera.fog.w>0.0 && camera.fog.w!=1.0 {return 1.0-exp(-distance*camera.fog.w);}
    return clamp((distance-camera.viewport.z)/(camera.viewport.w-camera.viewport.z),0.0,1.0);
}

@vertex
fn vs_hand(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) mode: f32,
    @location(5) tile: u32) -> VertexOut {
    // Separate arm/item FOV, including underwater and death camera modifiers.
    let f = 1.0/tan(radians(max(camera.sky.w,1.0))*0.5);
    let aspect = camera.viewport.x/camera.viewport.y;
    var out: VertexOut;
    out.position = vec4(position.x*f/aspect,position.y*f,
        -10.0/9.95*position.z-0.5/9.95,-position.z);
    out.position.z=out.position.w-out.position.z;
    out.uv_sd = vec4(uv, shade, 0.0);
    out.tint_hurt = vec4(tint, -1.0);
    out.mode_white = vec2(mode, 0.0);
    out.tile = tile;
    out.lit = vec4(floor(clamp(tint*shade,vec3(0.0),vec3(1.0))*255.0)/255.0, 0.0);
    if mode<3.5 {out.uv_sd = vec4(out.uv_sd.xy, floor(shade*255.0)/255.0, out.uv_sd.w);}
    return out;
}

@vertex
fn vs_hud(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) shade: f32, @location(4) mode: f32,
    @location(5) tile: u32) -> VertexOut {
    var out: VertexOut;
    out.position=vec4(position.x/camera.viewport.x*2.0-1.0,1.0-position.y/camera.viewport.y*2.0,0.0,1.0);
    // The inventory's player is hurt like the one in the world: mode + 64.
    let hurt=mode>=64.0;
    out.uv_sd = vec4(uv, shade, 0.0);
    out.tint_hurt = vec4(tint, select(-1.0,clamp(tint.r*shade,0.0,1.0),hurt));
    out.mode_white = vec2(mode-select(0.0,64.0,hurt), out.mode_white.y);
    out.tile = tile;
    if mode == 53.0 { out.uv_sd.w = position.z; }
    out.lit = vec4(floor(clamp(tint*shade,vec3(0.0),vec3(1.0))*255.0)/255.0, 0.0);
    return out;
}

fn sample_skin(packed: u32, uv: vec2<f32>) -> vec4<f32> {
    let layer = i32(packed&31u);
    let scale = 1u;
    let origin = vec2<u32>((packed>>5u)&63u,(packed>>11u)&63u)*scale;
    let size = vec2<u32>((packed>>17u)&63u,(packed>>23u)&63u)*scale;
    let pixel = clamp(vec2<i32>(floor(uv*vec2<f32>(size))),vec2<i32>(0),vec2<i32>(size)-vec2<i32>(1));
    return skin_texel(vec2<i32>(origin)+pixel,layer);
}

fn sample_tile(tile: u32, uv: vec2<f32>) -> vec4<f32> {
    let tile_size = vec2<u32>(256u,256u)/16u;
    let origin = vec2<u32>(tile%16u,tile/16u)*tile_size;
    let pixel = clamp(vec2<i32>(floor(uv*vec2<f32>(tile_size))),
        vec2<i32>(0),vec2<i32>(tile_size)-vec2<i32>(1));
    // Adreno 305 returns black for texelFetch on some textures; sample via sampler.
    let p = vec2<i32>(origin) + pixel;
    return textureSampleLevel(atlas, atlas_sampler,
        (vec2<f32>(p) + vec2(0.5)) / 256.0, 0.0);
}

fn sample_water_tile(tile: u32, uv: vec2<f32>) -> vec4<f32> {
    // RenderEngine repeats the flowing sprite in a 2x2 atlas area.
    var tile_uv = uv;
    if tile == 206u { tile_uv = fract(uv); }
    return sample_tile(tile, tile_uv);
}

fn sample_terrain_atlas(uv: vec2<f32>) -> vec4<f32> {
    let size = vec2<u32>(256u,256u);
    let pixel = clamp(vec2<i32>(floor(uv * vec2<f32>(size))), vec2(0), vec2<i32>(size) - vec2(1));
    return textureSampleLevel(atlas, atlas_sampler,
        (vec2<f32>(pixel) + vec2(0.5)) / 256.0, 0.0);
}

// Sky layers sit just inside the far end of reversed depth, past any terrain
// (about 967 blocks) but clear of OpenGL's clip-space rounding near zero.
const SKY_DEPTH: f32 = 1e-5;
// The view ray comes from the interpolated clip position, not the pixel
// position: World Resolution draws the scene into a target smaller than
// camera.viewport, which stays the window size for the HUD.
struct SkyRay {
    @builtin(position) position: vec4<f32>,
    @location(0) ndc: vec2<f32>,
}
fn sky_triangle(index: u32) -> SkyRay {
    var out: SkyRay;
    out.ndc=vec2(f32((index<<1u)&2u),f32(index&2u))*2.0-1.0;
    out.position=vec4(out.ndc,SKY_DEPTH,1.0);
    return out;
}
@vertex
fn vs_sky(@builtin(vertex_index) index: u32) -> SkyRay {
    return sky_triangle(index);
}

@fragment
fn fs_sky(in: SkyRay) -> @location(0) vec4<f32> {
    let far=camera.inverse_view_projection*vec4(in.ndc,1.0,1.0);
    let ray=normalize(far.xyz/far.w);
    // RenderGlobal's upper sky plane sits 16 blocks above the camera and uses
    // the same linear fog as terrain, so its colour approaches fog at the horizon.
    let plane_distance=16.0/max(ray.y,0.00001);
    let fog=fog_amount(plane_distance);
    return vec4(mix(camera.sky.rgb,camera.fog.rgb,fog),1.0);
}

struct Atmosphere {
    matrix: mat4x4<f32>,
    cloud: vec4<f32>,
    stars: vec4<f32>,
    celestial: vec4<u32>,
    cloud_origin: vec4<f32>,
    cloud_uv: vec4<f32>,
}
@group(1) @binding(1) var<uniform> atmosphere: Atmosphere;
struct SkyVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) shade: f32,
    @location(2) distance: f32,
}
// RenderGlobal.renderSky turns stars, sun and moon by the celestial angle about X.
fn celestial_turn(position: vec3<f32>) -> vec3<f32> {
    let s=sin(atmosphere.stars.x); let c=cos(atmosphere.stars.x);
    return vec3(position.x,c*position.y-s*position.z,s*position.y+c*position.z);
}
@vertex
fn vs_stars(@location(0) position: vec3<f32>) -> SkyVertex {
    let rotated=celestial_turn(position);
    var out: SkyVertex;
    out.position=atmosphere.matrix*vec4(rotated,1.0);
    out.position.z=SKY_DEPTH*out.position.w;
    out.uv=vec2(0.0);out.shade=1.0;out.distance=rotated.y;
    return out;
}
@fragment
fn fs_stars(in: SkyVertex) -> @location(0) vec4<f32> {
    if in.distance<0.0 {discard;}
    return vec4(vec3(atmosphere.stars.y),atmosphere.stars.y);
}
// Draw the celestial planes by intersecting the sky ray in their unrotated
// frame. A fullscreen triangle avoids clipping away the projected sky quads at
// the camera plane and uses exactly the same view direction as the sky backdrop.
@vertex
fn vs_celestial(@builtin(vertex_index) index: u32) -> SkyRay {
    return sky_triangle(index);
}
@fragment
fn fs_celestial(in: SkyRay) -> @location(0) vec4<f32> {
    if atmosphere.stars.z <= 0.0 {discard;}
    let point=camera.inverse_view_projection*vec4(in.ndc,1.0,1.0);
    let ray=normalize(point.xyz/point.w);
    if ray.y < 0.0 {discard;}
    let s=sin(atmosphere.stars.x); let c=cos(atmosphere.stars.x);
    // Inverse of celestial_turn: the sun plane is y=100, moon plane y=-100.
    let local=vec3(ray.x,c*ray.y+s*ray.z,-s*ray.y+c*ray.z);
    if abs(local.y)<0.000001 {discard;}
    let hit=local.xz*(100.0/abs(local.y));
    let sun=local.y>0.0;
    let half_size=select(20.0,30.0,sun);
    if any(abs(hit)>vec2(half_size)) {discard;}
    let uv=select(vec2(0.5-hit.x/40.0,0.5+hit.y/40.0),vec2(0.5)+hit/60.0,sun);
    let layer=select(atmosphere.celestial.y,atmosphere.celestial.x,sun);
    let texel=ui_texel(vec2<i32>(floor(uv*f32(256u))),i32(layer));
    return vec4(texel.rgb,texel.a*atmosphere.stars.z);
}
struct SunriseVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) height: f32,
}
@vertex
fn vs_sunrise(@location(0) position: vec3<f32>, @location(2) tint: vec3<f32>, @location(3) shade: f32) -> SunriseVertex {
    var out: SunriseVertex;
    out.position=atmosphere.matrix*vec4(position,1.0);
    out.position.z=SKY_DEPTH*out.position.w;
    out.color=vec4(tint,shade);out.height=position.y;
    return out;
}
@fragment
fn fs_sunrise(in: SunriseVertex) -> @location(0) vec4<f32> {
    if in.height<0.0 {discard;}
    return in.color;
}
@vertex
fn vs_clouds(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>, @location(3) shade: f32) -> SkyVertex {
    let origin = atmosphere.cloud_origin;
    let tex = atmosphere.cloud_uv;
    let relative = vec3((position.x - origin.x) * origin.w,
                        origin.y + position.y,
                        (position.z - origin.z) * origin.w);
    var out: SkyVertex;
    out.position = camera.relative_view_projection * vec4(relative, 1.0);
    out.uv = select(uv / tex.z + tex.xy, (uv + tex.xy) / tex.z, origin.w == 12.0);
    out.shade = shade;
    out.distance = length(relative);
    return out;
}
@fragment
fn fs_clouds(in: SkyVertex) -> @location(0) vec4<f32> {
    let texel = ui_pixel(fract(in.uv), 11);
    let alpha = texel.a * atmosphere.cloud.a;
    if alpha < 0.1 { discard; }
    let tint = atmosphere.cloud.rgb * in.shade;
    let fog = fog_amount(in.distance);
    return vec4(mix(texel.rgb * tint, camera.fog.rgb, fog), alpha);
}

// Weather geometry is already relative to the view position, independently of
// the entity batch origin. Texture V wraps to animate the falling rain sheets.
struct RainVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
    @location(2) distance: f32,
    @location(3) light: f32,
    @location(4) @interpolate(flat) layer: i32,
}
@vertex
fn vs_weather(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) tint: vec3<f32>, @location(3) alpha: f32,@location(4) mode:f32) -> RainVertex {
    var out: RainVertex;
    out.position=camera.relative_view_projection*vec4(position,1.0);
    out.uv=uv;out.alpha=alpha;out.distance=abs(out.position.w);out.light=tint.x;out.layer=select(12,16,mode>0.5);
    return out;
}
@fragment
fn fs_weather(in: RainVertex) -> @location(0) vec4<f32> {
    let texel=ui_pixel(fract(in.uv),in.layer);
    let alpha=texel.a*in.alpha;
    if alpha<=0.01 {discard;}
    let fog=fog_amount(in.distance);
    return vec4(mix(texel.rgb*in.light,camera.fog.rgb,fog),alpha);
}

// Painting and particle sheets keep their own resolution instead of enlarging
// every layer of the mob/armor array.
fn sample_sheet(layer: u32, uv: vec2<f32>) -> vec4<f32> {
    if layer==33u {
        let size=vec2<u32>(256u,256u);
        let pixel=clamp(vec2<i32>(floor(uv*vec2<f32>(size))),vec2<i32>(0),vec2<i32>(size)-vec2<i32>(1));
        return textureLoad(paintings,pixel,0);
    }
    if layer==34u {
        let size=vec2<u32>(256u,256u);
        let pixel=clamp(vec2<i32>(floor(uv*vec2<f32>(size))),vec2<i32>(0),vec2<i32>(size)-vec2<i32>(1));
        return textureLoad(particles,pixel,0);
    }
    let size=vec2<u32>(64u,64u);
    let pixel=clamp(vec2<i32>(floor(uv*vec2<f32>(size))),vec2<i32>(0),vec2<i32>(size)-vec2<i32>(1));
    return skin_texel(pixel,i32(layer));
}
