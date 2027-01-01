var<push_constant> ctx: Context;

struct Context {
    view_projection: mat4x4f,
}

struct VertexInput {
    @location(0) position: vec4f,
    @location(1) normal: vec4f,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f
}

@vertex
fn vert(in: VertexInput) -> VertexOutput {
    return VertexOutput(
        ctx.view_projection * in.position,
        in.position.xyz,
        in.normal.xyz
    );
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    // let normal = normalize(cross(dpdx(in.world), dpdy(in.world)));
    return vec4f(in.normal, 1.0);
}
