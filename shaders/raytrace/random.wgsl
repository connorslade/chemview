var<private> seed: u32 = 0u;

const PI: f32 = 3.14159265358979;

fn rand() -> f32 {
    seed = seed * 747796405u + 2891336453u;
    let f = f32(seed >> 9u) / f32(1u << 23u);
    return fract(f);
}

fn seed_rand(pos: vec2f, t: f32) {
    seed = (bitcast<u32>(pos.x) * 747796405u + 2891336453u)
        ^ (bitcast<u32>(pos.y) * 747796405u + 2891336453u)
        ^ (bitcast<u32>(t) * 747796405u + 2891336453u);
}

fn rand_unit_vector() -> vec3f {
    var z = rand() * 2.0 - 1.0;
    var a = rand() * 2.0 * PI;
    var r = sqrt(1.0 - z * z);

    return vec3(r * vec2(cos(a), sin(a)), z);
}

fn tangent_space(normal: vec3f, sample: vec3f) -> vec3f {
    var arbitrary = vec3f(1.0, 0.0, 0.0);
    if abs(normal.x) > 0.9 { arbitrary = vec3f(0.0, 1.0, 0.0); }
    else if abs(normal.y) > 0.9 { arbitrary = vec3f(0.0, 0.0, 1.0); }

    let tangent = normalize(cross(arbitrary, normal));
    let bitangent = cross(normal, tangent);
    return sample.x * tangent + sample.y * bitangent + sample.z * normal;
}

fn rand_hemisphere_vector(normal: vec3f) -> vec3f {
    let r = sqrt(rand());
    let theta = 2.0 * PI * rand();

    let sample = vec3f(
        r * cos(theta),
        r * sin(theta),
        sqrt(1.0 - r * r)
    );

    return tangent_space(normal, sample);
}
