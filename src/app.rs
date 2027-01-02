use tufa::{
    export::egui::{Align2, ComboBox, DragValue, Grid, Key, Widget, Window},
    interactive::fps::FpsTracker,
    prelude::*,
};

use crate::{
    chemistry::{Molecule, cif::OwnedMetadata},
    rendering::{Renderer, Settings, raster::RasterRenderer, raymarch::RayMarchRenderer},
};

pub struct App {
    pub molecule: Molecule,
    pub meta: OwnedMetadata,

    pub settings: Settings,
    pub raster: RasterRenderer,
    pub ray_march: RayMarchRenderer,

    pub fps: FpsTracker,
}

impl Interactive for App {
    fn ui(&mut self, gcx: GraphicsCtx, ctx: &Context) {
        self.settings.camera.active_toggle(ctx, Key::Escape);
        self.settings.camera.update(gcx, ctx);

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
                                ui.label(self.molecule.atoms().to_string());
                                ui.add_space(ui.available_width());
                            });
                            ui.end_row();

                            ui.label("Frame Rate");
                            ui.label(format!("{:.1}", self.fps.avg_frame_time().recip()));
                            ui.end_row();

                            ui.label("Renderer");
                            ComboBox::from_id_salt("renderer")
                                .selected_text(self.settings.renderer.name())
                                .show_ui(ui, |ui| {
                                    for renderer in Renderer::ALL {
                                        ui.selectable_value(
                                            &mut self.settings.renderer,
                                            renderer,
                                            renderer.name(),
                                        );
                                    }
                                });
                            ui.end_row();

                            ui.label("Van der waals");
                            DragValue::new(&mut self.settings.radius).speed(0.01).ui(ui);
                            ui.end_row();

                            ui.label("Wiggle");
                            ui.horizontal(|ui| {
                                DragValue::new(&mut self.settings.wiggle.1)
                                    .speed(0.1)
                                    .ui(ui);
                                ui.checkbox(&mut self.settings.wiggle.0, "");
                            });
                            ui.end_row();
                        });
                });
                ui.collapsing("Camera", |ui| self.settings.camera.ui(ui));
            });
    }

    fn render(&mut self, gcx: GraphicsCtx, pass: &mut RenderPass) {
        self.fps.update();

        match self.settings.renderer {
            Renderer::Raster => self.raster.draw(gcx, pass, &self.settings),
            Renderer::Raymarch => self.ray_march.draw(gcx, pass, &self.settings),
        }
    }

    fn device_event(&mut self, _gcx: GraphicsCtx, _device_id: DeviceId, event: &DeviceEvent) {
        self.settings.camera.device_event(event);
    }
}
