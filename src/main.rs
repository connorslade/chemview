use anyhow::Result;
use encase::ShaderType;
use tufa::{
    export::nalgebra::{Matrix4, Vector3},
    interactive::camera::InteractiveCamera,
    prelude::*,
};

use crate::{
    app::App,
    mesh::{GpuMesh, MeshBuilder, VERTEX_LAYOUT},
};

mod app;
mod mesh;

#[derive(ShaderType)]
struct Uniform {
    view_projection: Matrix4<f32>,
}

fn main() -> Result<()> {
    let gpu = Gpu::builder().with_push_constants().build()?;

    let render = gpu
        .render_pipeline(include_wgsl!("render.wgsl"))
        .vertex_layout(VERTEX_LAYOUT)
        .push_constants::<Uniform>()
        .finish();

    let mut app = App {
        camera: InteractiveCamera::default(),
        mesh: GpuMesh::empty(&gpu),
        render,
    };

    let mut mesh = MeshBuilder::empty();
    mesh.add_sphere(Vector3::zeros(), 1.0, 50);
    app.mesh.upload(&mesh);

    gpu.create_window(WindowAttributes::default().with_title("chemview"), app)
        .run()?;

    Ok(())
}
