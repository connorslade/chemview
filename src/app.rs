use tufa::{
    export::egui::{Key, Window},
    interactive::camera::InteractiveCamera,
    prelude::*,
};

use crate::Uniform;

pub struct App {
    pub camera: InteractiveCamera,
    pub render: RenderPipeline,

    pub indices: u32,
    pub index: IndexBuffer,
    pub vertex: VertexBuffer<Vertex>,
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
        });

        let range = 0..self.indices;
        self.render.draw(pass, &self.index, &self.vertex, range);
    }
}
