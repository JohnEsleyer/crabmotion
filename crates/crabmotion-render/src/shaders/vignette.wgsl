// Crabmotion Post-Processing WGSL Shader
struct Uniforms {
    radius: f32,
    softness: f32,
    aspect_ratio: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var color = textureSample(input_texture, texture_sampler, uv);
    let dist = distance(uv, vec2<f32>(0.5, 0.5));
    let vignette = smoothstep(uniforms.radius, uniforms.radius - uniforms.softness, dist);
    color.r *= vignette;
    color.g *= vignette;
    color.b *= vignette;
    return color;
}
