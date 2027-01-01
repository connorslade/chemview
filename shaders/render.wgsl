var<push_constant> ctx: Context;

struct Context {
    view_projection: mat4x4f,
    light_dir: vec3f,
    radius: f32,
    wiggle: f32,
    time: f32
}

struct VertexInput {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
}

struct Instance {
    @builtin(instance_index) index: u32,
    @location(2) position: vec3f,
    @location(3) color: vec3f,
    @location(4) radius: f32,
}

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) color: vec3f
}

@vertex
fn vert(vertex: VertexInput, instance: Instance) -> VertexOutput {
    let r = instance.radius * ctx.radius;
    var world = vertex.position * r + instance.position;

    if ctx.wiggle != 0 {
        var state = instance.index;
        world += (vec3(
            perlin(rand_u32(&state), ctx.time * rand(&state) + rand(&state)),
            perlin(rand_u32(&state), ctx.time * rand(&state) + rand(&state)),
            perlin(rand_u32(&state), ctx.time * rand(&state) + rand(&state)),
        ) * 2.0 - 1.0) * r * ctx.wiggle;
    }

    var out = VertexOutput();
    out.position = ctx.view_projection * vec4(world, 1.0);
    out.normal = vertex.normal;
    out.color = instance.color;

    return out;
}

@fragment
fn frag(in: VertexOutput) -> @location(0) vec4f {
    let shade = blinn_phong(in.normal, ctx.light_dir);
    return vec4(in.color * shade, 1.0);
}

fn blinn_phong(normal: vec3f, light: vec3f) -> f32 {
    let diffuse = max(dot(normal, light), 0.0);
    let reflect_dir = reflect(-light, normal);
    let specular = pow(max(dot(light, reflect_dir), 0.0), 32.0);

    return diffuse + specular + 0.1;
}
