use std::f32::consts::{PI, TAU};

use encase::ShaderType;
use tufa::{
    bindings::buffer::{IndexBuffer, VertexBuffer},
    export::{
        nalgebra::{Vector3, Vector4},
        wgpu::{RenderPass, VertexAttribute, VertexBufferLayout, VertexFormat, VertexStepMode},
    },
    gpu::Gpu,
    pipeline::render::RenderPipeline,
};

pub const VERTEX_LAYOUT: VertexBufferLayout = VertexBufferLayout {
    array_stride: 48,
    step_mode: VertexStepMode::Vertex,
    attributes: &[
        VertexAttribute {
            format: VertexFormat::Float32x4,
            offset: 0,
            shader_location: 0,
        },
        VertexAttribute {
            format: VertexFormat::Float32x4,
            offset: 4 * 4,
            shader_location: 1,
        },
        VertexAttribute {
            format: VertexFormat::Float32x4,
            offset: 4 * 8,
            shader_location: 2,
        },
    ],
};

#[derive(ShaderType)]
pub struct Vertex {
    position: Vector4<f32>,
    normal: Vector4<f32>,
    color: Vector4<f32>,
}

pub struct GpuMesh {
    indices: u32,
    index: IndexBuffer,
    vertex: VertexBuffer<Vertex>,
}

impl GpuMesh {
    pub fn empty(gpu: &Gpu) -> Self {
        Self {
            indices: 0,
            index: gpu.create_index(&[]),
            vertex: gpu.create_vertex(&[]),
        }
    }

    pub fn upload(&mut self, builder: &MeshBuilder) {
        self.vertex.upload(&builder.vertices);
        self.index.upload(&builder.faces);
        self.indices = builder.faces.len() as u32;
    }

    pub fn draw(&self, pipeline: &mut RenderPipeline, pass: &mut RenderPass) {
        pipeline.draw(pass, &self.index, &self.vertex, 0..self.indices);
    }
}

pub struct MeshBuilder {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<u32>,
}

impl Vertex {
    pub fn new(position: Vector3<f32>) -> Self {
        Self {
            position: position.push(1.0),
            normal: Vector4::zeros(),
            color: Vector4::zeros(),
        }
    }

    pub fn with_normal(self, normal: Vector3<f32>) -> Self {
        Self {
            normal: normal.to_homogeneous(),
            ..self
        }
    }

    pub fn with_color(self, color: Vector3<f32>) -> Self {
        Self {
            color: color.push(1.0),
            ..self
        }
    }

    pub fn add(self, builder: &mut MeshBuilder) -> u32 {
        let idx = builder.vertices.len() as u32;
        builder.vertices.push(self);
        idx
    }
}

impl MeshBuilder {
    pub fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            faces: Vec::new(),
        }
    }

    pub fn add_face(&mut self, face: [u32; 3]) {
        self.faces.extend_from_slice(&face);
    }

    pub fn add_quad(&mut self, quad: [u32; 4]) {
        self.add_face([quad[0], quad[2], quad[1]]);
        self.add_face([quad[1], quad[2], quad[3]]);
    }
}

impl MeshBuilder {
    // from my project mslicer (https://mslicer.com)
    /// Adds a sphere mesh with the specified number of vertices along the pitch and azimuth.
    pub fn add_sphere(
        &mut self,
        center: Vector3<f32>,
        color: Vector3<f32>,
        radius: f32,
        precision: u32,
    ) {
        let north = Vertex::new(center + Vector3::z() * radius)
            .with_normal(Vector3::z())
            .with_color(color)
            .add(self);
        let south = Vertex::new(center - Vector3::z() * radius)
            .with_normal(-Vector3::z())
            .with_color(color)
            .add(self);
        let first = south + 1;

        for i_phi in 1..precision {
            let phi = i_phi as f32 / precision as f32 * PI;
            for i_theta in 0..precision {
                let theta = i_theta as f32 / precision as f32 * TAU;
                let dir = Vector3::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos());
                Vertex::new(center + dir * radius)
                    .with_normal(dir)
                    .with_color(color)
                    .add(self);
            }
        }

        let last = first + precision * (precision - 2);
        for i in 0..precision {
            let j = (i + 1) % precision;
            self.add_face([north, first + i, first + j]);
            self.add_face([south, last + j, last + i]);
        }

        for ring in 0..(precision - 2) {
            let curr = first + precision * ring;
            let next = first + precision * (ring + 1);
            for i in 0..precision {
                let j = (i + 1) % precision;
                self.add_quad([curr + i, curr + j, next + i, next + j]);
            }
        }
    }
}
