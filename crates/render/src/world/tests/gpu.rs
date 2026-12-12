//! The graphics layer's parts that run without a device: the shader, which
//! the graphics library's own compiler checks, and the vertex bytes.

use wgpu::naga;

use crate::look::Rgb;
use crate::world::canvas::{Rgba, Vertex};
use crate::world::gpu::{
    FRAGMENT_ENTRY, FRAGMENT_ENTRY_LINEAR, SHADER, VERTEX_BYTES, VERTEX_ENTRY, encode_vertices,
    take_oversized,
};

/// The shader parses and validates, and has the entry points the pipeline
/// names: a fault here would otherwise show only on a real window.
#[test]
fn the_shader_is_valid_and_has_the_pipelines_entry_points() {
    let module = naga::front::wgsl::parse_str(SHADER).expect("the shader parses");
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("the shader validates");
    let entry = |name: &str, stage: naga::ShaderStage| {
        module
            .entry_points
            .iter()
            .any(|e| e.name == name && e.stage == stage)
    };
    assert!(entry(VERTEX_ENTRY, naga::ShaderStage::Vertex));
    assert!(entry(FRAGMENT_ENTRY, naga::ShaderStage::Fragment));
    assert!(entry(FRAGMENT_ENTRY_LINEAR, naga::ShaderStage::Fragment));
}

/// A corner's pixel position becomes the device's coordinates: -1 at the
/// left and bottom, 1 at the right and top; its colour follows as four
/// bytes, red first.
#[test]
fn vertices_are_encoded_in_the_devices_coordinates() {
    let colour = Rgba::translucent(Rgb::hex(0x102030), 0.5);
    let corners = [[0.0, 0.0], [200.0, 100.0], [50.0, 25.0]];
    let vertices: Vec<Vertex> = corners
        .iter()
        .map(|&position| Vertex { position, colour })
        .collect();
    // What the list held before is replaced.
    let mut bytes = vec![0xFF; 5];
    encode_vertices(&vertices, [200, 100], &mut bytes);
    assert_eq!(bytes.len(), 3 * VERTEX_BYTES);
    let float =
        |at: usize| f32::from_ne_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let expected = [[-1.0, 1.0], [1.0, -1.0], [-0.5, 0.5]];
    for (k, [x, y]) in expected.into_iter().enumerate() {
        let start = k * VERTEX_BYTES;
        assert_eq!((float(start), float(start + 4)), (x, y), "corner {k}");
        assert_eq!(&bytes[start + 8..start + 12], &[0x10, 0x20, 0x30, 128]);
    }
}

/// A frame of more bytes than one buffer holds is taken out of the kept
/// list, which is left with no storage, and cut to what the buffer holds; a
/// frame that fits stays where it is, storage and all.
#[test]
fn a_frame_larger_than_one_buffer_is_not_kept() {
    let frame = vec![7u8; 6 * VERTEX_BYTES];
    let largest = 3 * VERTEX_BYTES as u64;

    let mut kept = frame.clone();
    let taken = take_oversized(&mut kept, largest).expect("the frame is too large");
    assert_eq!(taken, frame[..3 * VERTEX_BYTES]);
    assert_eq!((kept.len(), kept.capacity()), (0, 0));

    for fits in [frame.len() as u64, frame.len() as u64 + 1] {
        let mut kept = frame.clone();
        let capacity = kept.capacity();
        assert_eq!(take_oversized(&mut kept, fits), None);
        assert_eq!(kept, frame);
        assert_eq!(kept.capacity(), capacity);
    }
}
