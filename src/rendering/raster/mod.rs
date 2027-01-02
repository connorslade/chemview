use std::time::Instant;

use encase::ShaderType;
use tufa::{
    export::nalgebra::{Matrix4, Vector3},
    include_shader,
    prelude::*,
};

use crate::{
    chemistry::Molecule,
    rendering::{
        Settings,
        raster::{
            mesh::{GpuMesh, MeshBuilder},
            vertex::{INSTANCE_LAYOUT, Instance, VERTEX_LAYOUT},
        },
    },
};

mod mesh;
mod vertex;

pub struct RasterRenderer {
    start: Instant,

    count: u32,
    instances: VertexBuffer<Instance>,
    mesh: GpuMesh,

    render: RenderPipeline,
    background: RenderPipeline,
}

#[derive(ShaderType)]
struct Uniform {
    view_projection: Matrix4<f32>,
    light_dir: Vector3<f32>,
    radius: f32,
    wiggle: f32,
    time: f32,
}

impl RasterRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        let render = gpu
            .render_pipeline(include_shader!(/"shaders/raster" => "render.wgsl", "../random.wgsl"))
            .vertex_layout(VERTEX_LAYOUT)
            .instance_layout(INSTANCE_LAYOUT)
            .push_constants::<Uniform>()
            .finish();

        let background = gpu
            .render_pipeline(include_shader!(/"shaders/raster" => "background.wgsl"))
            .push_constants::<Vector3<f32>>()
            .finish();

        Self {
            start: Instant::now(),
            count: 0,
            instances: gpu.create_vertex(&[]),
            mesh: GpuMesh::empty(gpu),
            render,
            background,
        }
    }

    pub fn with_precision(mut self, precision: u32) -> Self {
        let mut sphere = MeshBuilder::empty();
        sphere.add_sphere(Vector3::zeros(), 1.0, precision);
        self.mesh.upload(&sphere);
        self
    }

    pub fn with_molecule(mut self, molecule: &Molecule) -> Self {
        self.update(molecule);
        self
    }

    pub fn update(&mut self, molecule: &Molecule) {
        let instances = (molecule.atoms.iter())
            .map(|atom| Instance {
                center: atom.position,
                color: atom.element.color(),
                radius: atom.element.radius(),
            })
            .collect::<Vec<_>>();

        self.count = instances.len() as u32;
        self.instances.upload(&instances);
    }

    pub fn draw(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass, settings: &Settings) {
        let Settings {
            camera,
            radius,
            wiggle,
            ..
        } = settings;

        self.render.set_push_constants(&Uniform {
            view_projection: camera.view_projection(gcx.aspect()),
            light_dir: -camera.facing(),
            radius: *radius,
            wiggle: if wiggle.0 { wiggle.1 } else { 0.0 },
            time: self.start.elapsed().as_secs_f32() * 10.0,
        });

        self.background
            .set_push_constants(&Vector3::new(1.0, 1.0, 1.0));
        self.background.quad().call(pass);

        self.mesh
            .draw(&mut self.render)
            .instance(&self.instances, 0..self.count)
            .call(pass);
    }
}
