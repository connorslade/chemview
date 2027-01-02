use encase::{ArrayLength, ShaderType};
use tufa::{export::nalgebra::Vector3, include_shader, prelude::*};

use crate::{chemistry, rendering::Settings};

pub struct RayMarchRenderer {
    molecule: StorageBuffer<Molecule, Immutable>,
    render: RenderPipeline,
}

#[derive(ShaderType)]
struct Uniform {
    camera: Camera,
}

#[derive(ShaderType)]
struct Camera {
    position: Vector3<f32>,
    facing: Vector3<f32>,
    fov: f32,
    aspect: f32,
}

#[derive(ShaderType, Default)]
struct Molecule {
    length: ArrayLength,
    #[size(runtime)]
    atoms: Vec<Atom>,
}

#[derive(ShaderType)]
struct Atom {
    position: Vector3<f32>,
    radius: f32,
}

impl RayMarchRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        let molecule = gpu.create_storage(&Molecule::default());
        let render = gpu
            .render_pipeline(
                include_shader!(/"shaders/raymarch" => "render.wgsl", "ray.wgsl", "molecule.wgsl"),
            )
            .bind(&molecule, ShaderStages::FRAGMENT)
            .push_constants::<Uniform>()
            .finish();

        Self { molecule, render }
    }

    pub fn with_molecule(mut self, molecule: &chemistry::Molecule) -> Self {
        self.update(molecule);
        self
    }

    pub fn update(&mut self, molecule: &chemistry::Molecule) {
        let atoms = (molecule.atoms.iter())
            .map(|atom| Atom {
                position: atom.position,
                radius: atom.element.radius(),
            })
            .collect::<Vec<_>>();

        self.molecule.upload(&Molecule {
            length: ArrayLength,
            atoms,
        });
    }

    pub fn draw(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass, settings: &Settings) {
        let Settings { camera, .. } = settings;

        self.render.set_push_constants(&Uniform {
            camera: Camera {
                position: camera.position,
                facing: camera.facing(),
                fov: camera.fov,
                aspect: gcx.aspect(),
            },
        });

        self.render.quad().call(pass);
    }
}
