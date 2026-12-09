// One instanced quad per unit or projectile; the fragment shader cuts the shape out.

struct View {
    scale: vec2<f32>,
    offset: vec2<f32>,
};
@group(0) @binding(0) var<uniform> view: View;

struct Instance {
    @location(0) pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) rot: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) shape_team: vec2<u32>,
    @location(5) health: f32,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) shape_team: vec2<u32>,
    @location(3) health: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, inst: Instance) -> VsOut {
    let corner = vec2<f32>(f32(vertex & 1u), f32((vertex >> 1u) & 1u)) * 2.0 - 1.0;
    let scaled = corner * inst.half_size;
    let rotated = vec2<f32>(
        scaled.x * inst.rot.x - scaled.y * inst.rot.y,
        scaled.x * inst.rot.y + scaled.y * inst.rot.x,
    );
    var out: VsOut;
    out.clip = vec4<f32>((inst.pos + rotated) * view.scale + view.offset, 0.0, 1.0);
    out.local = corner;
    out.color = inst.color;
    out.shape_team = inst.shape_team;
    out.health = inst.health;
    return out;
}

fn shape_distance(shape: u32, p: vec2<f32>) -> f32 {
    let q = abs(p);
    switch shape {
        case 0u: { return length(p) - 1.0; }
        case 1u: { return max(q.x, q.y) - 0.9; }
        case 2u: { return max(q.x * 0.866 + p.y * 0.5, -p.y) - 0.6; }
        case 3u: { return max(q.x * 0.866 + q.y * 0.5, q.y) - 0.85; }
        default: { return q.x + q.y - 1.0; }
    }
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let d = shape_distance(in.shape_team.x, in.local);
    let aa = max(fwidth(d), 0.0001);
    let coverage = 1.0 - smoothstep(-aa, aa, d);
    var rgb = in.color.rgb * (0.55 + 0.45 * in.health);
    // Team pattern: the second team carries diagonal stripes as well as its colour.
    if in.shape_team.y == 1u {
        let stripe = step(0.5, fract((in.local.x + in.local.y) * 2.5));
        rgb = rgb * (0.75 + 0.25 * stripe);
    }
    // Outline.
    let edge = smoothstep(-0.22, -0.22 + aa, d);
    rgb = mix(rgb, rgb * 0.35, edge);
    return vec4<f32>(rgb, coverage * in.color.a);
}
