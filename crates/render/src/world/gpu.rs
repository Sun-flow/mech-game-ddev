//! The thin graphics layer: one pipeline that draws coloured triangles with
//! their opacity, and the buffer the draw list is uploaded to.

use super::canvas::{DrawList, Vertex};
use crate::device::Frame;

/// The shader of the world's triangles.
pub(super) const SHADER: &str = include_str!("shader.wgsl");

/// The shader's entry points.
pub(super) const VERTEX_ENTRY: &str = "vs_main";
/// The fragment entry for a surface that is handed the tables' values.
pub(super) const FRAGMENT_ENTRY: &str = "fs_main";
/// The fragment entry for a surface that encodes sRGB itself.
pub(super) const FRAGMENT_ENTRY_LINEAR: &str = "fs_linear_target";

/// The bytes of one corner in the vertex buffer: its position in the
/// device's coordinates (two 32-bit floats), then its colour (four bytes,
/// red first).
pub(super) const VERTEX_BYTES: usize = 12;

/// The pipeline and the vertex buffer.
pub(super) struct GpuPainter {}

impl GpuPainter {
    /// The pipeline for surfaces of `format`.
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> GpuPainter {
        todo!()
    }

    /// Uploads `list` and draws it into `frame`, a surface of `surface`
    /// (width, height) physical pixels.
    pub(super) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &mut Frame,
        list: &DrawList,
        surface: [u32; 2],
    ) {
        todo!()
    }
}

/// The bytes of `vertices` for the vertex buffer, their positions turned
/// from physical pixels on a surface of `surface` (width, height) into the
/// device's coordinates: -1 at the left and bottom, 1 at the right and top.
pub(super) fn encode_vertices(vertices: &[Vertex], surface: [u32; 2]) -> Vec<u8> {
    todo!()
}
