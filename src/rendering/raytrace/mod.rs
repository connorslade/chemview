use std::time::Instant;

use encase::{ArrayLength, ShaderType};
use tufa::{export::nalgebra::Vector3, include_shader, prelude::*};

use crate::{chemistry, rendering::Settings};

pub struct RaytraceRenderer {
    start: Instant,

    molecule: StorageBuffer<Molecule, Immutable>,
    render: RenderPipeline,
}

#[derive(ShaderType)]
struct Uniform {
    camera: Camera,
    samples: u32,
    max_bounces: u32,
    t: f32,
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
    color: Vector3<f32>,
    radius: f32,
}

impl RaytraceRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        let molecule = gpu.create_storage(&Molecule::default());
        let render = gpu
            .render_pipeline(include_shader!(/"shaders/raytrace" =>
                    "render.wgsl", "ray.wgsl", "molecule.wgsl", "random.wgsl"))
            .bind(&molecule, ShaderStages::FRAGMENT)
            .push_constants::<Uniform>()
            .finish();

        Self {
            start: Instant::now(),
            molecule,
            render,
        }
    }

    pub fn with_molecule(mut self, molecule: &chemistry::Molecule) -> Self {
        self.update(molecule);
        self
    }

    pub fn update(&mut self, molecule: &chemistry::Molecule) {
        let atoms = (molecule.atoms.iter())
            .map(|atom| Atom {
                position: atom.position,
                color: atom.element.color(),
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
            samples: 1,
            max_bounces: 10,
            t: self.start.elapsed().as_secs_f32(),
        });

        self.render.quad().call(pass);
    }
}
