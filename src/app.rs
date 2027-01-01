use tufa::{
    export::egui::{Align2, Key, Window},
    interactive::{camera::InteractiveCamera, fps::FpsTracker},
    prelude::*,
};

use crate::{
    Uniform,
    crystallography::{atoms::Atoms, meta::OwnedMetadata},
    mesh::{GpuMesh, Instance},
};

pub struct App {
    pub atoms: Atoms,
    pub meta: OwnedMetadata,

    pub fps: FpsTracker,
    pub camera: InteractiveCamera,
    pub instances: VertexBuffer<Instance>,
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
                ui.collapsing("Stats", |ui| {
                    ui.label(format!("FPS: {:.1}", self.fps.avg_frame_time().recip()))
                });
                ui.collapsing("Camera", |ui| self.camera.ui(ui));
            });
    }

    fn render(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass) {
        self.fps.update();
        self.render.set_push_constants(&Uniform {
            view_projection: self.camera.view_projection(gcx.aspect()),
            light_dir: -self.camera.facing(),
        });

        self.mesh
            .draw(&mut self.render)
            .instance(&self.instances, 0..self.atoms.count())
            .call(pass);
    }

    fn device_event(&mut self, _gcx: GraphicsCtx, _device_id: DeviceId, event: &DeviceEvent) {
        self.camera.device_event(event);
    }
}
