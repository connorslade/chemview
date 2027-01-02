var<push_constant> ctx: Context;

struct Context {
    camera: Camera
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
    let ray = camera_ray(ctx.camera, in.uv);

    let hit = hit_molecule(ray);
    if is_hit(hit) {
        let shade = blinn_phong(hit.normal, -ctx.camera.facing);
        return vec4(vec3(shade), 1.0);
    }

    return vec4(0.0); // bg color
}

fn blinn_phong(normal: vec3f, light: vec3f) -> f32 {
    let diffuse = max(dot(normal, light), 0.0);
    let reflect_dir = reflect(-light, normal);
    let specular = pow(max(dot(light, reflect_dir), 0.0), 32.0);

    return diffuse + specular + 0.1;
}
