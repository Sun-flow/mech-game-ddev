//! The thin graphics layer: one pipeline that draws coloured triangles with
//! their opacity, and the buffer the draw list is uploaded to each frame.
//! It needs a window, so only its shader and its vertex bytes are tested
//! here; the rest is checked on a real window.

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

/// The bytes of one triangle.
const TRIANGLE_BYTES: usize = 3 * VERTEX_BYTES;

/// The smallest vertex buffer made, in bytes.
const MIN_BUFFER_BYTES: u64 = 1 << 16;

/// The layout of a corner, as [`encode_vertices`] writes it.
const ATTRIBUTES: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Unorm8x4,
];

/// The pipeline and the vertex buffer.
pub(super) struct GpuPainter {
    pipeline: wgpu::RenderPipeline,
    /// The vertex buffer, made on the first frame and grown when a frame
    /// needs more.
    vertices: Option<wgpu::Buffer>,
    /// The frame's vertices as the bytes of that buffer, kept so that a
    /// frame seldom allocates.
    bytes: Vec<u8>,
}

impl GpuPainter {
    /// The pipeline for surfaces of `format`: no depth, no stencil, no face
    /// culled, each triangle blended over what is there by its opacity.
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> GpuPainter {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("world"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let fragment_entry = if format.is_srgb() {
            FRAGMENT_ENTRY_LINEAR
        } else {
            FRAGMENT_ENTRY
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("world"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(VERTEX_ENTRY),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX_BYTES as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(fragment_entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        GpuPainter {
            pipeline,
            vertices: None,
            bytes: Vec::new(),
        }
    }

    /// Uploads `list` and draws it into `frame`, a surface of `surface`
    /// (width, height) physical pixels, inside the list's clip rectangle,
    /// over what the frame holds. Whether the frame fitted one buffer: when
    /// it did not, the painter has kept none of its bytes, and the caller
    /// should let go of the list's storage as well.
    pub(super) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &mut Frame,
        list: &DrawList,
        surface: [u32; 2],
    ) -> bool {
        encode_vertices(&list.vertices, surface, &mut self.bytes);
        let largest = whole_triangles(device.limits().max_buffer_size);
        let oversized = take_oversized(&mut self.bytes, largest);
        if oversized.is_some() {
            tracing::warn!(
                triangles = list.vertices.len() / 3,
                "the world has more triangles than one buffer holds; the rest are not drawn"
            );
        }
        let fitted = oversized.is_none();
        let bytes: &[u8] = oversized.as_deref().unwrap_or(&self.bytes);
        if bytes.is_empty() {
            return fitted;
        }
        let buffer = buffer_for(&mut self.vertices, device, bytes.len() as u64);
        queue.write_buffer(buffer, 0, bytes);

        let mut pass = frame
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame.target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        let clip = list.clip;
        pass.set_scissor_rect(clip.x, clip.y, clip.width, clip.height);
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, buffer.slice(..bytes.len() as u64));
        pass.draw(0..(bytes.len() / VERTEX_BYTES) as u32, 0..1);
        fitted
    }
}

/// A frame's bytes when they are more than the `largest` buffer holds: taken
/// out of `kept`, which is left with no storage, and cut to `largest`. The
/// caller draws from them and drops them, so a frame that large is not held
/// for the painter's life. `None`, and `kept` untouched, when they fit.
pub(super) fn take_oversized(kept: &mut Vec<u8>, largest: u64) -> Option<Vec<u8>> {
    if kept.len() as u64 <= largest {
        return None;
    }
    let mut bytes = std::mem::take(kept);
    bytes.truncate(largest as usize);
    Some(bytes)
}

/// A vertex buffer of at least `size` bytes: the one kept in `kept`, or a
/// new one twice as large as needed, so that it seldom grows.
fn buffer_for<'a>(
    kept: &'a mut Option<wgpu::Buffer>,
    device: &wgpu::Device,
    size: u64,
) -> &'a wgpu::Buffer {
    let buffer = match kept.take() {
        Some(buffer) if buffer.size() >= size => buffer,
        _ => {
            let limit = whole_triangles(device.limits().max_buffer_size);
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("world vertices"),
                size: size
                    .saturating_mul(2)
                    .max(MIN_BUFFER_BYTES)
                    .min(limit)
                    .max(size),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        }
    };
    kept.insert(buffer)
}

/// The largest number of bytes, up to `limit`, that holds whole triangles.
fn whole_triangles(limit: u64) -> u64 {
    limit - limit % TRIANGLE_BYTES as u64
}

/// The bytes of `vertices` for the vertex buffer, their positions turned
/// from physical pixels on a surface of `surface` (width, height) into the
/// device's coordinates: -1 at the left and bottom, 1 at the right and top.
/// They replace what `bytes` held.
pub(super) fn encode_vertices(vertices: &[Vertex], surface: [u32; 2], bytes: &mut Vec<u8>) {
    let (width, height) = (surface[0].max(1) as f32, surface[1].max(1) as f32);
    bytes.clear();
    bytes.reserve(vertices.len() * VERTEX_BYTES);
    for vertex in vertices {
        let [x, y] = vertex.position;
        bytes.extend_from_slice(&(x / width * 2.0 - 1.0).to_ne_bytes());
        bytes.extend_from_slice(&(1.0 - y / height * 2.0).to_ne_bytes());
        let colour = vertex.colour;
        bytes.extend_from_slice(&[colour.r, colour.g, colour.b, colour.a]);
    }
}
