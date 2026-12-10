//! Clipping a mesh to another, by hand-computed areas.

use crate::look::Triangle;
use crate::world::clip::clip_mesh;

fn area(mesh: &[Triangle]) -> f32 {
    mesh.iter()
        .map(|[a, b, c]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0)
        .sum()
}

/// The square from (0, 0) to (2, 2), as two triangles wound the crate's way.
fn square() -> Vec<Triangle> {
    vec![
        [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0]],
        [[0.0, 0.0], [2.0, 2.0], [0.0, 2.0]],
    ]
}

#[test]
fn a_mesh_clipped_to_a_triangle_keeps_what_lies_inside() {
    // The triangle (1, -1), (3, 1), (1, 3) holds the points with x >= 1,
    // y >= x - 2 and x + y <= 4: of the square, the half with x >= 1, of
    // area 1 x 2 = 2.
    let window = [[[1.0, -1.0], [3.0, 1.0], [1.0, 3.0]]];
    let clipped = clip_mesh(&square(), &window);
    assert!((area(&clipped) - 2.0).abs() < 1e-5, "{}", area(&clipped));
    for triangle in &clipped {
        for p in triangle {
            assert!(p[0] >= 1.0 - 1e-5 && p[0] + p[1] <= 4.0 + 1e-5, "{p:?}");
        }
        let [a, b, c] = *triangle;
        let doubled = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(doubled > 0.0, "wound the crate's way");
    }
}

#[test]
fn a_mesh_clipped_to_a_larger_one_is_whole_and_to_a_distant_one_is_gone() {
    let large = [[[-10.0, -10.0], [10.0, -10.0], [0.0, 10.0]]];
    assert!((area(&clip_mesh(&square(), &large)) - 4.0).abs() < 1e-5);
    let distant = [[[10.0, 10.0], [12.0, 10.0], [10.0, 12.0]]];
    assert!(clip_mesh(&square(), &distant).is_empty());
    // A window of two triangles covers the square's parts once each.
    assert!((area(&clip_mesh(&square(), &square())) - 4.0).abs() < 1e-5);
}
