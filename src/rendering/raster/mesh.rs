use std::f32::consts::{PI, TAU};

use tufa::{
    bindings::buffer::{IndexBuffer, VertexBuffer},
    export::nalgebra::Vector3,
    gpu::Gpu,
    pipeline::render::{DrawBuilder, RenderPipeline},
};

use crate::rendering::raster::vertex::Vertex;

pub struct GpuMesh {
    indices: u32,
    index: IndexBuffer,
    vertex: VertexBuffer<Vertex>,
}

pub struct MeshBuilder {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<u32>,
}

impl GpuMesh {
    pub fn new(gpu: &Gpu, mesh: &MeshBuilder) -> Self {
        Self {
            indices: mesh.faces.len() as u32,
            index: gpu.create_index(&mesh.faces),
            vertex: gpu.create_vertex(&mesh.vertices),
        }
    }

    pub fn empty(gpu: &Gpu) -> Self {
        Self::new(gpu, &MeshBuilder::empty())
    }

    pub fn upload(&mut self, mesh: &MeshBuilder) {
        self.indices = mesh.faces.len() as u32;
        self.index.upload(&mesh.faces);
        self.vertex.upload(&mesh.vertices);
    }

    pub fn draw<'a>(&self, pipeline: &'a mut RenderPipeline) -> DrawBuilder<'a> {
        pipeline.mesh(&self.index, &self.vertex, 0..self.indices)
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
    pub fn add_sphere(&mut self, center: Vector3<f32>, radius: f32, precision: u32) {
        let north = Vertex::new(center + Vector3::z() * radius)
            .with_normal(Vector3::z())
            .add(self);
        let south = Vertex::new(center - Vector3::z() * radius)
            .with_normal(-Vector3::z())
            .add(self);
        let first = south + 1;

        for i_phi in 1..precision {
            let phi = i_phi as f32 / precision as f32 * PI;
            for i_theta in 0..precision {
                let theta = i_theta as f32 / precision as f32 * TAU;
                let dir = Vector3::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos());
                Vertex::new(center + dir * radius)
                    .with_normal(dir)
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
