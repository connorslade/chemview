use tufa::{
    export::egui::{Align2, Key, Window},
    interactive::camera::InteractiveCamera,
    prelude::*,
};

use crate::{Uniform, crystallography::meta::OwnedMetadata, mesh::GpuMesh};

pub struct App {
    pub camera: InteractiveCamera,
    pub meta: OwnedMetadata,

    pub render: RenderPipeline,
    pub mesh: GpuMesh,
}

impl Interactive for App {
    fn ui(&mut self, gcx: GraphicsCtx, ctx: &Context) {
        self.camera.active_toggle(ctx, Key::Escape);
        self.camera.update(gcx, ctx);

        Window::new("chemview")
            .resizable([false, false])
            .anchor(Align2::LEFT_TOP, [16.0, 16.0])
            .show(ctx, |ui| {
                ui.set_width(250.0);

                self.meta.ui(ui);
                ui.separator();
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
