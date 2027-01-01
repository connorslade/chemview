var<push_constant> ctx: Context;

struct Context {
    view_projection: mat4x4f,
    light_dir: vec3f
}

struct VertexInput {
    @location(0) position: vec4f,
    @location(1) normal: vec4f,
    @location(2) color: vec4f,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f
}

@vertex
fn vert(in: VertexInput) -> VertexOutput {
    return VertexOutput(
        ctx.view_projection * in.position,
        in.position.xyz,
        in.normal.xyz,
        in.color
    );
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    let shade = blinn_phong(in.normal, ctx.light_dir);
    return vec4(in.color.rgb * shade, in.color.w);
}

fn blinn_phong(normal: vec3f, light: vec3f) -> f32 {
    let diffuse = max(dot(normal, light), 0.0);
    let reflect_dir = reflect(-light, normal);
    let specular = pow(max(dot(light, reflect_dir), 0.0), 32.0);

    return diffuse + specular + 0.1;
}
