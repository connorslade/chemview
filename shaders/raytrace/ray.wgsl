struct Camera {
    position: vec3f,
    facing: vec3f,
    fov: f32,
    aspect: f32
}

struct Ray {
    origin: vec3f,
    direction: vec3f
}

struct Hit {
    position: vec3f,
    normal: vec3f,
    color: vec3f,
    t: f32
}

fn camera_ray(camera: Camera, uv: vec2f) -> Ray {
    let right = -normalize(cross(vec3f(0, 1, 0), camera.facing));
    let up = normalize(cross(camera.facing, right));

    let pos = vec2(uv.x, 1 - uv.y) * 2.0 - 1.0;
    let fov_scale = tan(camera.fov * 0.5);
    let deflect = pos * vec2(camera.aspect, 1.0) * fov_scale;

    let direction = normalize(camera.facing + right * deflect.x + up * deflect.y);
    return Ray(camera.position, direction);
}

const SPECULAR_PROBABILITY: f32 = 0.3;
const ROUGHNESS: f32 = 0.9;
const SPECULAR_COLOR: vec3f = vec3f(1.0);

fn scatter(hit: Hit, ray: ptr<function, Ray>) -> vec3f {
    let is_specular = f32(rand() < SPECULAR_PROBABILITY);
    let smoothness = 1.0 - ROUGHNESS;

    let diffuse = rand_hemisphere_vector(hit.normal);
    let specular = reflect(ray.direction, hit.normal);

    ray.direction = mix(diffuse, specular, smoothness * is_specular);
    ray.origin = hit.position + hit.normal * 0.0001;
    return mix(hit.color, SPECULAR_COLOR, is_specular);
}


fn is_hit(hit: Hit) -> bool {
    return hit.t >= 0.0;
}

fn miss() -> Hit {
    return Hit(vec3(0.0), vec3(0.0), vec3(0.0), -1.0);
}
