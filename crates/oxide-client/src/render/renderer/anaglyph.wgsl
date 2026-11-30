@group(0) @binding(0) var left_eye: texture_2d<f32>;
@group(0) @binding(1) var right_eye: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32> {
    let p=array<vec2<f32>,3>(vec2(-1.,-1.),vec2(3.,-1.),vec2(-1.,3.));
    return vec4(p[i],0.,1.);
}
@fragment fn fs(@builtin(position) p:vec4<f32>)->@location(0) vec4<f32> {
    let l=textureLoad(left_eye,vec2<i32>(p.xy),0).rgb;
    let r=textureLoad(right_eye,vec2<i32>(p.xy),0).rgb;
    return vec4(dot(l,vec3(0.299,0.587,0.114)),r.g,r.b,1.);
}
