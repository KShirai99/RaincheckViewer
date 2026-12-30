// Exact transparency stores 16 mantissa bits of reverse Z and three tie bits.
struct Optics { inv_proj: mat4x4f, lens: vec4f }
@group(1) @binding(0) var<uniform> optics: Optics;
var<private> chosen: i32;
var<private> circle: f32;

fn keep_place(place: u32) -> bool {
    let depth = bitcast<f32>((((place >> 19u) + 96u) << 23u) | (((place >> 3u) & 65535u) << 7u));
    let v = optics.inv_proj * vec4f(0, 0, depth, 1);
    let z = max(0.001, -v.z / max(1e-10, v.w));
    let l = optics.lens;
    let c = lens_circle(z, l.x, l.y, l.z, l.w);

    // A strand just behind focus must keep its own radius when a distant
    // window enters the pixel. Split halfway to the lens's far blur limit,
    // using the same boundary for the whole frame, including empty glass.
    // 髪と窓が両方ともピントの奥にあっても、別々にぼかす。
    let far_limit = min(l.w, l.x * l.y / max(l.y, l.z));
    let rear = select(-1, -2, c < -max(1.5, 0.5 * far_limit));
    let band = select(select(0, rear, c < -0.75), 1, c > 0.75);
    if (band != chosen) { return false; }
    circle = max(circle, abs(c));
    return true;
}

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0, 1);
}

struct Planes {
    @location(0) light: vec4u,
    @location(1) coverage_radius: vec4u,
}

@fragment fn split(@builtin(position) clip: vec4f) -> Planes {
    var out: Planes;
    // Back to front, with focus in channel 2.
    for (var i = 0u; i < 4u; i++) {
        chosen = i32(i) - 2;
        circle = 0.0;
        let p = blend_compose(clip, true);
        out.light[i] = blend_pack(p.light);
        out.coverage_radius[i] = pack2x16float(vec2f(1.0 - p.through, circle));
    }
    return out;
}
