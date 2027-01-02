use tufa::interactive::camera::InteractiveCamera;

pub mod raster;
pub mod raymarch;

pub struct Settings {
    pub renderer: Renderer,
    pub camera: InteractiveCamera,

    pub radius: f32,
    pub wiggle: (bool, f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Renderer {
    Raster,
    Raymarch,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            renderer: Renderer::Raster,
            radius: 1.0,
            wiggle: (false, 0.1),
            camera: InteractiveCamera::default().with_speed(50.0),
        }
    }
}

impl Renderer {
    pub const ALL: [Self; 2] = [Self::Raster, Self::Raymarch];

    pub fn name(&self) -> &str {
        match self {
            Renderer::Raster => "Raster",
            Renderer::Raymarch => "Raymarch",
        }
    }
}
