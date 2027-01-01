use tufa::export::nalgebra::Vector3;

use crate::{crystallography::Block, mesh::MeshBuilder};

pub struct CrystallographicAtoms {
    atoms: Vec<Atom>,
}

struct Atom {
    position: Vector3<f32>,
}

impl CrystallographicAtoms {
    pub fn new(block: &Block<'_>) -> Option<Self> {
        let view = block.table_view([
            "atom_site.type_symbol",
            "atom_site.Cartn_x",
            "atom_site.Cartn_y",
            "atom_site.Cartn_z",
        ])?;

        let mut atoms = Vec::new();
        for [_atom, x, y, z] in view.into_iter() {
            atoms.push(Atom {
                position: Vector3::new(x.parse().ok()?, y.parse().ok()?, z.parse().ok()?),
            });
        }

        Some(Self { atoms })
    }

    pub fn mesh(&self) -> MeshBuilder {
        let mut out = MeshBuilder::empty();

        for atom in self.atoms.iter() {
            out.add_sphere(atom.position, 1.0, 20);
        }

        out
    }
}
