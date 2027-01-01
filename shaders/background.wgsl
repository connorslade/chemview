var<push_constant> color: vec3f;

struct VertexInput {
    @location(0) position: vec3f,
    @location(1) uv: vec2f,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
}

@vertex
fn vert(vertex: VertexInput) -> VertexOutput {
    return VertexOutput(vec4(vertex.position.xy, 1.0, 1.0));
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    return vec4(color, 1.0);
}
