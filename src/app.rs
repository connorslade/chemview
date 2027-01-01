use std::time::Instant;

use tufa::{
    export::{
        egui::{Align2, DragValue, Grid, Key, Widget, Window},
        nalgebra::Vector3,
    },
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

    pub radius: f32,
    pub wiggle: (bool, f32),

    pub start: Instant,
    pub fps: FpsTracker,
    pub camera: InteractiveCamera,
    pub instances: VertexBuffer<Instance>,
    pub render: RenderPipeline,
    pub background: RenderPipeline,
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
                ui.collapsing("Rendering", |ui| {
                    Grid::new("rendering")
                        .num_columns(2)
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label("Atoms");
                            ui.horizontal(|ui| {
                                ui.label(self.atoms.count().to_string());
                                ui.add_space(ui.available_width());
                            });
                            ui.end_row();

                            ui.label("Frame Rate");
                            ui.label(format!("{:.1}", self.fps.avg_frame_time().recip()));
                            ui.end_row();

                            ui.label("Van der waals");
                            DragValue::new(&mut self.radius).speed(0.01).ui(ui);
                            ui.end_row();

                            ui.label("Wiggle");
                            ui.horizontal(|ui| {
                                DragValue::new(&mut self.wiggle.1).speed(0.1).ui(ui);
                                ui.checkbox(&mut self.wiggle.0, "");
                            });
                            ui.end_row();
                        });
                });
                ui.collapsing("Camera", |ui| self.camera.ui(ui));
            });
    }

    fn render(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass) {
        self.fps.update();
        self.render.set_push_constants(&Uniform {
            view_projection: self.camera.view_projection(gcx.aspect()),
            light_dir: -self.camera.facing(),
            radius: self.radius,
            wiggle: if self.wiggle.0 { self.wiggle.1 } else { 0.0 },
            time: self.start.elapsed().as_secs_f32() * 10.0,
        });

        self.background
            .set_push_constants(&Vector3::new(1.0, 1.0, 1.0));
        self.background.quad().call(pass);

        self.mesh
            .draw(&mut self.render)
            .instance(&self.instances, 0..self.atoms.count())
            .call(pass);
    }

    fn device_event(&mut self, _gcx: GraphicsCtx, _device_id: DeviceId, event: &DeviceEvent) {
        self.camera.device_event(event);
    }
}
