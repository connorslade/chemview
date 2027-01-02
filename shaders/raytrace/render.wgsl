var<push_constant> ctx: Context;

struct Context {
    camera: Camera,
    samples: u32,
    max_bounces: u32,
    t: f32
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
    seed_rand(in.uv, ctx.t);
    let ray = camera_ray(ctx.camera, in.uv);

    var out = vec3(0.0);
    for (var i = 0u; i < ctx.samples; i++) {
        out += sample(ray);
    }

    return vec4(out / f32(ctx.samples), 1.0);
}

fn sample(camera: Ray) -> vec3f {
    var ray = camera;
    var color = vec3(1.0);
    var light = vec3(0.0);

    for (var i = 0u; i < ctx.max_bounces; i++) {
        let hit = hit_molecule(ray);
        if !is_hit(hit) {
            light += vec3(1.0) * dot(ray.direction, -ctx.camera.facing);
            break;
        }

        color *= scatter(hit, &ray);
    }

    return color * light;
}
