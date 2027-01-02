fn rand(state: ptr<function, u32>) -> f32 {
    *state = *state * 747796405u + 2891336453u;
    let f = f32(*state >> 9u) / f32(1u << 23u);
    return fract(f);
}

fn rand_u32(state: ptr<function, u32>) -> u32 {
    *state = *state * 747796405u + 2891336453u;
    return *state;
}

fn scramble(a: u32, b: u32) -> u32 {
    return (a * 747796405u + 2891336453u) ^ (b * 747796405u + 2891336453u);
}

fn perlin(seed: u32, x: f32) -> f32 {
    let a = scramble(seed, u32(floor(x)));
    let b = scramble(seed, u32(ceil(x)));

    return mix(
        f32(a >> 9u) / f32(1u << 23u),
        f32(b >> 9u) / f32(1u << 23u),
        fract(x)
    );
}
