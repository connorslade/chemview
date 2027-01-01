use tufa::export::nalgebra::Vector3;

use crate::{crystallography::Block, mesh::Instance};

#[derive(Clone)]
pub struct Atoms {
    atoms: Vec<PlacedAtom>,
}

#[derive(Clone)]
struct PlacedAtom {
    element: Element,
    position: Vector3<f32>, // in Å
}

#[derive(Clone, Copy)]
struct Element(u8);

impl Element {
    /// Van der Waals radius
    pub fn radius(&self) -> f32 {
        Self::RADII
            .get(self.0 as usize)
            .copied()
            .unwrap_or_default()
    }

    pub fn color(&self) -> Vector3<f32> {
        let hex = Self::COLORS.get(self.0 as usize).unwrap_or(&0xFF1493);

        let red = (hex >> 16) & 0xFF;
        let green = (hex >> 8) & 0xFF;
        let blue = hex & 0xFF;

        Vector3::new(red, green, blue).map(|x| x as f32 / 255.0)
    }

    pub fn from_symbol(symbol: &str) -> Option<Self> {
        (Self::SYMBOLS.iter())
            .position(|x| x.eq_ignore_ascii_case(symbol))
            .map(|i| Element(i as u8))
    }
}

impl Atoms {
    pub fn new(block: &Block<'_>) -> Option<Self> {
        let view = block.table_view([
            "atom_site.type_symbol",
            "atom_site.Cartn_x",
            "atom_site.Cartn_y",
            "atom_site.Cartn_z",
        ])?;

        let mut atoms = Vec::new();
        for [atom, x, y, z] in view.into_iter() {
            atoms.push(PlacedAtom {
                element: Element::from_symbol(atom)?,
                position: Vector3::new(x.parse().ok()?, y.parse().ok()?, z.parse().ok()?),
            });
        }

        Some(Self { atoms })
    }

    pub fn count(&self) -> u32 {
        self.atoms.len() as u32
    }

    pub fn instances(&self) -> Vec<Instance> {
        self.atoms
            .iter()
            .map(|atom| Instance {
                center: atom.position,
                color: atom.element.color(),
                radius: atom.element.radius(),
            })
            .collect()
    }
}

impl Element {
    const SYMBOLS: [&str; 118] = [
        "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S",
        "Cl", "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga",
        "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd",
        "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm",
        "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os",
        "Ir", "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa",
        "U", "Np", "Pu", "Am", "Cm", "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg",
        "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc", "Lv", "Ts", "Og",
    ];

    /// From [A cartography of the van der Waals territories](https://doi.org/10.1039/c3dt50599e)
    const RADII: [f32; 99] = [
        1.20, 1.43, 2.12, 1.98, 1.91, 1.77, 1.66, 1.50, 1.46, 1.58, 2.50, 2.51, 2.25, 2.19, 1.90,
        1.89, 1.82, 1.83, 2.73, 2.62, 2.58, 2.46, 2.42, 2.45, 2.45, 2.44, 2.40, 2.40, 2.38, 2.39,
        2.32, 2.29, 1.88, 1.82, 1.86, 2.25, 3.21, 2.84, 2.75, 2.52, 2.56, 2.45, 2.44, 2.46, 2.44,
        2.15, 2.53, 2.49, 2.43, 2.42, 2.47, 1.99, 2.04, 2.06, 3.48, 3.03, 2.98, 2.88, 2.92, 2.95,
        0.0, 2.90, 2.87, 2.83, 2.79, 2.87, 2.81, 2.83, 2.79, 2.80, 2.74, 2.63, 2.53, 2.57, 2.49,
        2.48, 2.41, 2.29, 2.32, 2.45, 2.47, 2.60, 2.54, 0.0, 0.0, 0.0, 0.0, 0.0, 2.8, 2.93, 2.88,
        2.71, 2.82, 2.81, 2.83, 3.05, 3.4, 3.05, 2.7,
    ];

    /// From [Jmol](https://jmol.sourceforge.net/jscolors/)
    const COLORS: [u32; 109] = [
        0xFFFFFF, 0xD9FFFF, 0xCC80FF, 0xC2FF00, 0xFFB5B5, 0x909090, 0x3050F8, 0xFF0D0D, 0x90E050,
        0xB3E3F5, 0xAB5CF2, 0x8AFF00, 0xBFA6A6, 0xF0C8A0, 0xFF8000, 0xFFFF30, 0x1FF01F, 0x80D1E3,
        0x8F40D4, 0x3DFF00, 0xE6E6E6, 0xBFC2C7, 0xA6A6AB, 0x8A99C7, 0x9C7AC7, 0xE06633, 0xF090A0,
        0x50D050, 0xC88033, 0x7D80B0, 0xC28F8F, 0x668F8F, 0xBD80E3, 0xFFA100, 0xA62929, 0x5CB8D1,
        0x702EB0, 0x00FF00, 0x94FFFF, 0x94E0E0, 0x73C2C9, 0x54B5B5, 0x3B9E9E, 0x248F8F, 0x0A7D8C,
        0x006985, 0xC0C0C0, 0xFFD98F, 0xA67573, 0x668080, 0x9E63B5, 0xD47A00, 0x940094, 0x429EB0,
        0x57178F, 0x00C900, 0x70D4FF, 0xFFFFC7, 0xD9FFC7, 0xC7FFC7, 0xA3FFC7, 0x8FFFC7, 0x61FFC7,
        0x45FFC7, 0x30FFC7, 0x1FFFC7, 0x00FF9C, 0x00E675, 0x00D452, 0x00BF38, 0x00AB24, 0x4DC2FF,
        0x4DA6FF, 0x2194D6, 0x267DAB, 0x266696, 0x175487, 0xD0D0E0, 0xFFD123, 0xB8B8D0, 0xA6544D,
        0x575961, 0x9E4FB5, 0xAB5C00, 0x754F45, 0x428296, 0x420066, 0x007D00, 0x70ABFA, 0x00BAFF,
        0x00A1FF, 0x008FFF, 0x0080FF, 0x006BFF, 0x545CF2, 0x785CE3, 0x8A4FE3, 0xA136D4, 0xB31FD4,
        0xB31FBA, 0xB30DA6, 0xBD0D87, 0xC70066, 0xCC0059, 0xD1004F, 0xD90045, 0xE00038, 0xE6002E,
        0xEB0026,
    ];
}
