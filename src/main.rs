use anyhow::Result;
use encase::ShaderType;
use tufa::{export::nalgebra::Matrix4, interactive::camera::InteractiveCamera, prelude::*};

use crate::app::App;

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
        .push_constants::<Uniform>()
        .finish();

    let vertex = gpu.create_vertex_empty(0);
    let index = gpu.create_index_empty(0);

    let app = App {
        camera: InteractiveCamera::default(),
        render,

        indices: 0,
        index,
        vertex,
    };

    gpu.create_window(WindowAttributes::default().with_title("chemview"), app)
        .run()?;

    Ok(())
}
