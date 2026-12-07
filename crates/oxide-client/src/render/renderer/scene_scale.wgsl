struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;

struct VertexInput {
    @location(0) position: vec2<f32>,
}

@vertex fn vs(in: VertexInput) -> VertexOutput {
    return VertexOutput(vec4(in.position, 0.0, 1.0), in.position * vec2(0.5, -0.5) + vec2(0.5));
}

@fragment fn fs(vertex: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(image, linear_sampler, vertex.uv);
}

// Android presents the frame upside down without a surface transform, so the
// whole frame (world, HUD and menus) is rotated 180° here.
@fragment fn fs_flip(vertex: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(image, linear_sampler, vec2(1.0) - vertex.uv);
}
