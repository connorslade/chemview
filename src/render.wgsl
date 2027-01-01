var<push_constant> ctx: Context;

struct Context {
    view_projection: mat4x4f,
    light_dir: vec3f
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
    let color = vec3(1.0);

    let shade = blinn_phong(in.normal, ctx.light_dir);
    return vec4f(color * shade, 1.0);
}

fn blinn_phong(normal: vec3f, light: vec3f) -> f32 {
    let diffuse = max(dot(normal, light), 0.0);
    let reflect_dir = reflect(-light, normal);
    let specular = pow(max(dot(light, reflect_dir), 0.0), 32.0);

    return diffuse + specular + 0.1;
}
