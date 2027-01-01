use std::fs;

use anyhow::{Context, Result};
use encase::ShaderType;
use tufa::{
    export::nalgebra::{Matrix4, Vector3},
    interactive::camera::InteractiveCamera,
    prelude::*,
};

use crate::{
    app::App,
    crystallography::{CrystallographicFile, atoms::Atoms, meta::OwnedMetadata},
    mesh::{GpuMesh, VERTEX_LAYOUT},
};

mod app;
mod crystallography;
mod mesh;

#[derive(ShaderType)]
struct Uniform {
    view_projection: Matrix4<f32>,
    light_dir: Vector3<f32>,
}

fn main() -> Result<()> {
    let source = fs::read_to_string("../Sample Data/1K4C.cif")?;
    let cif = CrystallographicFile::parse(&source)?;
    let block = cif.blocks.values().next().unwrap();

    let meta = OwnedMetadata::new(block);
    let atoms = Atoms::new(block).context("Invalid atoms section")?;

    let gpu = Gpu::builder().with_push_constants().build()?;
    let render = gpu
        .render_pipeline(include_wgsl!("render.wgsl"))
        .vertex_layout(VERTEX_LAYOUT)
        .push_constants::<Uniform>()
        .finish();

    let mut app = App {
        camera: InteractiveCamera::default().with_speed(50.0),
        meta,

        mesh: GpuMesh::empty(&gpu),
        render,
    };
    app.mesh.upload(&atoms.mesh());

    gpu.create_window(app).with_title("chemview").run()?;

    Ok(())
}
