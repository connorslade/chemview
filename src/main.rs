use std::{fs, time::Instant};

use anyhow::{Context, Result};
use encase::ShaderType;
use tufa::{
    export::nalgebra::{Matrix4, Vector3},
    include_shader,
    interactive::{camera::InteractiveCamera, fps::FpsTracker},
    prelude::*,
};

use crate::{
    app::App,
    crystallography::{CrystallographicFile, atoms::Atoms, meta::OwnedMetadata},
    mesh::{GpuMesh, INSTANCE_LAYOUT, MeshBuilder, VERTEX_LAYOUT},
};

mod app;
mod crystallography;
mod mesh;

#[derive(ShaderType)]
struct Uniform {
    view_projection: Matrix4<f32>,
    light_dir: Vector3<f32>,
    radius: f32,
    wiggle: f32,
    time: f32,
}

fn main() -> Result<()> {
    let source = fs::read_to_string("../Sample Data/1K4C.cif")?;
    let cif = CrystallographicFile::parse(&source)?;
    let block = cif.blocks.values().next().unwrap();

    let meta = OwnedMetadata::new(block);
    let atoms = Atoms::new(block).context("Invalid atoms section")?;

    let gpu = Gpu::builder().with_push_constants().build()?;
    let instances = gpu.create_vertex(&atoms.instances());

    let render = gpu
        .render_pipeline(include_shader!("../shaders/" ++ "render.wgsl", "random.wgsl"))
        .vertex_layout(VERTEX_LAYOUT)
        .instance_layout(INSTANCE_LAYOUT)
        .push_constants::<Uniform>()
        .finish();

    let background = gpu
        .render_pipeline(include_shader!("../shaders/" ++ "background.wgsl"))
        .push_constants::<Vector3<f32>>()
        .finish();

    let mut sphere = MeshBuilder::empty();
    sphere.add_sphere(Vector3::zeros(), 1.0, 25);

    gpu.create_window(App {
        atoms,
        meta,

        radius: 1.0,
        wiggle: (false, 0.1),

        start: Instant::now(),
        fps: FpsTracker::new(),
        camera: InteractiveCamera::default().with_speed(50.0),
        instances,
        mesh: GpuMesh::new(&gpu, &sphere),
        render,
        background,
    })
    .with_title("chemview")
    .run()?;

    Ok(())
}
