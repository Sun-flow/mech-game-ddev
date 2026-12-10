// The world's triangles (SPECS.md section 5.1): each corner arrives in the
// graphics device's own coordinates with its colour as the spec's tables
// write it (sRGB), and the colour is painted as it is. A surface that
// encodes sRGB itself is handed linear light instead.

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec4<f32>,
};

@vertex
fn vs_main(@location(0) position: vec2<f32>, @location(1) colour: vec4<f32>) -> Corner {
    var corner: Corner;
    corner.position = vec4<f32>(position, 0.0, 1.0);
    corner.colour = colour;
    return corner;
}

@fragment
fn fs_main(corner: Corner) -> @location(0) vec4<f32> {
    return corner.colour;
}

// The sRGB curve, from an encoded channel to linear light.
fn to_linear(encoded: f32) -> f32 {
    if encoded <= 0.04045 {
        return encoded / 12.92;
    }
    return pow((encoded + 0.055) / 1.055, 2.4);
}

@fragment
fn fs_linear_target(corner: Corner) -> @location(0) vec4<f32> {
    let c = corner.colour;
    return vec4<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b), c.a);
}
