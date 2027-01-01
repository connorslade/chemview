use tufa::interactive::camera::InteractiveCamera;

pub mod raster;

pub struct Settings {
    pub camera: InteractiveCamera,

    pub radius: f32,
    pub wiggle: (bool, f32),
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            radius: 1.0,
            wiggle: (false, 0.1),
            camera: InteractiveCamera::default().with_speed(50.0),
        }
    }
}
