use bytemuck::{Pod, Zeroable};
use tufa::export::{
    nalgebra::Vector3,
    wgpu::{VertexAttribute, VertexBufferLayout, VertexFormat, VertexStepMode},
};

use crate::rendering::raster::mesh::MeshBuilder;

pub const VERTEX_LAYOUT: VertexBufferLayout = VertexBufferLayout {
    array_stride: 4 * 6,
    step_mode: VertexStepMode::Vertex,
    attributes: &[
        VertexAttribute {
            format: VertexFormat::Float32x3,
            offset: 0,
            shader_location: 0,
        },
        VertexAttribute {
            format: VertexFormat::Float32x3,
            offset: 4 * 3,
            shader_location: 1,
        },
    ],
};

pub const INSTANCE_LAYOUT: VertexBufferLayout = VertexBufferLayout {
    array_stride: 4 * 7,
    step_mode: VertexStepMode::Instance,
    attributes: &[
        VertexAttribute {
            format: VertexFormat::Float32x3,
            offset: 0,
            shader_location: 2,
        },
        VertexAttribute {
            format: VertexFormat::Float32x3,
            offset: 4 * 3,
            shader_location: 3,
        },
        VertexAttribute {
            format: VertexFormat::Float32,
            offset: 4 * 6,
            shader_location: 4,
        },
    ],
};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    position: Vector3<f32>,
    normal: Vector3<f32>,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Instance {
    pub center: Vector3<f32>,
    pub color: Vector3<f32>,
    pub radius: f32,
}

impl Vertex {
    pub fn new(position: Vector3<f32>) -> Self {
        Self {
            position,
            normal: Vector3::zeros(),
        }
    }

    pub fn with_normal(self, normal: Vector3<f32>) -> Self {
        Self { normal, ..self }
    }

    pub fn add(self, builder: &mut MeshBuilder) -> u32 {
        let idx = builder.vertices.len() as u32;
        builder.vertices.push(self);
        idx
    }
}
