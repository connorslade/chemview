use encase::{ArrayLength, ShaderType};
use tufa::{
    export::nalgebra::{Vector2, Vector3},
    include_shader,
    prelude::*,
};

use crate::{chemistry, rendering::Settings};

pub struct RaytraceRenderer {
    viewport: Vector2<u64>,
    accumulation: StorageBuffer<Vec<Vector3<f32>>, Mutable>,
    last_camera: Camera,
    iteration: u32,
    frame: u32,

    molecule: StorageBuffer<Molecule, Immutable>,
    trace: ComputePipeline,
    render: RenderPipeline,
}

#[derive(ShaderType)]
struct TraceUniform {
    camera: Camera,
    viewport: Vector2<u32>,
    samples: u32,
    max_bounces: u32,
    iteration: u32,
    frame: u32,
}

#[derive(ShaderType)]
struct RenderUniform {
    viewport: Vector2<u32>,
    window: Vector2<u32>,
    position: Vector2<f32>,
    scale: f32,
}

#[derive(Default, Clone, PartialEq, ShaderType)]
struct Camera {
    position: Vector3<f32>,
    facing: Vector3<f32>,
    fov: f32,
    aspect: f32,
}

#[derive(Default, ShaderType)]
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
        let accumulation = gpu.create_storage(&Vec::new());

        let trace = gpu
            .compute_pipeline(include_shader!(/"shaders/raytrace" =>
                    "trace.wgsl", "ray.wgsl", "molecule.wgsl", "random.wgsl"))
            .bind(&molecule)
            .bind(&accumulation)
            .push_constants::<TraceUniform>()
            .finish();
        let render = gpu
            .render_pipeline(include_shader!(/"shaders/raytrace" => "render.wgsl"))
            .bind(&accumulation, ShaderStages::FRAGMENT)
            .push_constants::<RenderUniform>()
            .finish();

        Self {
            viewport: Vector2::zeros(),
            accumulation,
            last_camera: Camera::default(),
            iteration: 0,
            frame: 0,

            molecule,
            trace,
            render,
        }
    }

    pub fn with_viewport(mut self, viewport: Vector2<u64>) -> Self {
        self.viewport = viewport;
        self.accumulation
            .upload(&vec![Vector3::zeros(); (viewport.x * viewport.y) as usize]);

        self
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

        let aspect = self.viewport.y as f32 / self.viewport.x as f32;
        let camera = Camera {
            position: camera.position,
            facing: camera.facing(),
            fov: camera.fov,
            aspect,
        };

        if camera != self.last_camera {
            self.last_camera = camera.clone();
            self.iteration = 0;
        }

        self.trace.set_push_constants(&TraceUniform {
            camera,
            viewport: self.viewport.cast(),
            samples: 1,
            max_bounces: 10,
            iteration: self.iteration,
            frame: self.frame,
        });
        self.iteration += 1;
        self.frame += 1;

        let workgroups = self.viewport.map(|x| x.div_ceil(8) as u32).push(1);
        self.trace.queue_dispatch(workgroups);

        let window = gcx.window.inner_size();
        self.render.set_push_constants(&RenderUniform {
            viewport: self.viewport.cast(),
            window: Vector2::new(window.width, window.height),
            position: Vector2::zeros(),
            scale: 1.0,
        });
        self.render.quad().call(pass);
    }
}
