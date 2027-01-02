var<push_constant> ctx: Context;
@group(0) @binding(0) var<storage, read_write> accumulation: array<vec3f>;

struct Context {
    viewport: vec2u,
    window: vec2u,
    position: vec2f,
    scale: f32
}

struct VertexInput {
    @location(0) position: vec4<f32>,
    @location(1) uv: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vert(vertex: VertexInput) -> VertexOutput {
    return VertexOutput(vertex.position, vertex.uv);
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    let uv = (in.uv - 0.5) * vec2f(ctx.window) / vec2f(ctx.viewport) / ctx.scale + 0.5;
    if uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 {
        return vec4(vec3(0.5), 1.0);
    }

    let pixel = vec2u(uv * vec2f(ctx.viewport));
    let pixel_idx = pixel.y * ctx.viewport.x + pixel.x;
    return vec4(accumulation[pixel_idx], 1.0);
}
