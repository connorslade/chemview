use tufa::{
    export::egui::{Key, Window},
    interactive::camera::InteractiveCamera,
    prelude::*,
};

use crate::{Uniform, mesh::GpuMesh};

pub struct App {
    pub camera: InteractiveCamera,
    pub render: RenderPipeline,
    pub mesh: GpuMesh,
}

impl Interactive for App {
    fn ui(&mut self, gcx: GraphicsCtx, ctx: &Context) {
        self.camera.active_toggle(ctx, Key::Escape);
        self.camera.update(gcx, ctx);

        Window::new("chemview").show(ctx, |ui| {
            ui.collapsing("Camera", |ui| self.camera.ui(ui));
        });
    }

    fn render(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass) {
        self.render.set_push_constants(&Uniform {
            view_projection: self.camera.view_projection(gcx.aspect()),
            light_dir: -self.camera.facing(),
        });

        self.mesh.draw(&mut self.render, pass);
    }

    fn device_event(&mut self, _gcx: GraphicsCtx, _device_id: DeviceId, event: &DeviceEvent) {
        self.camera.device_event(event);
    }
}
