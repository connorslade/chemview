use tufa::export::nalgebra::Vector3;

use crate::chemistry::{Atom, Element, cif::Block};

#[derive(Clone)]
pub struct Molecule {
    pub atoms: Vec<Atom>,
}

impl Molecule {
    pub fn from_cif(block: &Block<'_>) -> Option<Self> {
        let view = block.table_view([
            "atom_site.type_symbol",
            "atom_site.Cartn_x",
            "atom_site.Cartn_y",
            "atom_site.Cartn_z",
        ])?;

        let mut atoms = Vec::new();
        for [atom, x, y, z] in view.into_iter() {
            atoms.push(Atom {
                element: Element::from_symbol(atom)?,
                position: Vector3::new(x.parse().ok()?, y.parse().ok()?, z.parse().ok()?),
            });
        }

        Some(Self { atoms })
    }

    pub fn atoms(&self) -> u32 {
        self.atoms.len() as u32
    }
}
