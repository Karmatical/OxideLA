struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;

@vertex fn vs(@builtin(vertex_index) corner: u32) -> VertexOutput {
    let position = array(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[corner];
    return VertexOutput(vec4(position, 0.0, 1.0), position * vec2(0.5, -0.5) + vec2(0.5));
}

@fragment fn fs(vertex: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(image, linear_sampler, vertex.uv);
}
