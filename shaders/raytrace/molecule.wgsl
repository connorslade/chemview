@group(0) @binding(0) var<storage, read> molecule: Molecule;

struct Molecule {
    length: u32,
    atoms: array<Atom>
}

struct Atom {
    position: vec3f,
    color: vec3f,
    radius: f32
}

fn hit_molecule(ray: Ray) -> Hit {
    var out = miss();

    for (var i = 0u; i < molecule.length; i++) {
        let atom = molecule.atoms[i];
        let hit = hit_atom(atom, ray);

        if is_hit(hit) && (hit.t < out.t || !is_hit(out)) {
            out = hit;
        }
    }

    return out;
}

// modified from my ray tracer
// ↪ https://github.com/connorslade/ray-tracing/blob/f55310bfff2b6ded46773820b6a8aa491d9f60b2/shaders/types.wgsl
fn hit_atom(atom: Atom, ray: Ray) -> Hit {
    let oc = atom.position - ray.origin;
    let h = dot(ray.direction, oc);
    let c = dot(oc, oc) - atom.radius * atom.radius;
    let discriminant = h * h - c;

    if discriminant < 0 { return miss(); }

    let t = h - sqrt(discriminant);
    let position = ray.origin + ray.direction * t;
    let normal = normalize(position - atom.position);
    return Hit(position, normal, atom.color, t);
}
