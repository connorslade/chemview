var<push_constant> ctx: Context;

@group(0) @binding(0) var<storage, read> molecule: Molecule;
@group(0) @binding(1) var<storage, read_write> accumulation: array<vec3f>;

struct Context {
    camera: Camera,
    viewport: vec2u,
    samples: u32,
    max_bounces: u32,
    iteration: u32,
    frame: u32,
}

@compute
@workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    if global_id.x >= ctx.viewport.x || global_id.y >= ctx.viewport.y { return; }

    let pixel_idx = global_id.y * ctx.viewport.x + global_id.x;
    seed = (pixel_idx * 2479898233) ^ (ctx.frame * 98379842);
    let uv = vec2f(global_id.xy) / vec2f(ctx.viewport);
    let ray = camera_ray(ctx.camera, uv);

    var color = vec3(0.0);
    for (var i = 0u; i < ctx.samples; i++) { color += sample(ray); }
    color /= f32(ctx.samples);

    accumulation[pixel_idx] = (accumulation[pixel_idx] * f32(ctx.iteration) + color) / f32(ctx.iteration + 1);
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
