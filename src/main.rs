use std::fs;

use anyhow::{Context, Result};
use tufa::{export::nalgebra::Vector2, prelude::*};

use crate::{
    app::App,
    chemistry::{
        Molecule,
        cif::{CrystallographicFile, OwnedMetadata},
    },
    rendering::{raster::RasterRenderer, raytrace::RaytraceRenderer},
};

mod app;
mod chemistry;
mod rendering;

fn main() -> Result<()> {
    let source = fs::read_to_string("../Sample Data/1K4C.cif")?;
    let cif = CrystallographicFile::parse(&source)?;
    let block = cif.blocks.values().next().unwrap();

    let meta = OwnedMetadata::new(block);
    let molecule = Molecule::from_cif(block).context("Invalid atoms section")?;

    let gpu = Gpu::builder().with_push_constants().build()?;
    gpu.create_window(App {
        settings: Default::default(),
        raster: RasterRenderer::new(&gpu)
            .with_precision(50)
            .with_molecule(&molecule),
        raytrace: RaytraceRenderer::new(&gpu)
            .with_viewport(Vector2::new(2048, 2048))
            .with_molecule(&molecule),

        molecule,
        meta,

        fps: Default::default(),
    })
    .with_title("chemview")
    .run()?;

    Ok(())
}
