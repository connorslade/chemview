var<push_constant> ctx: Context;

struct Context {
    view_projection: mat4x4f,
}

struct VertexInput {
    @location(0) pos: vec4f,
    @location(1) uv: vec2f
}

struct VertexOutput {
    @builtin(position) pos: vec4f
}

@vertex
fn vert(in: VertexInput) -> VertexOutput {
    return VertexOutput(ctx.view_projection * in.pos);
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    return vec4f(1.0, 0.0, 0.0, 1.0);
}
