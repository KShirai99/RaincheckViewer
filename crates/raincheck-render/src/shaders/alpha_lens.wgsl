// Each channel holds one premultiplied layer from alpha_planes.wgsl.
// Sample light and coverage together. An empty tap contributes zero to both.
@group(0) @binding(0) var light: texture_2d<u32>;
@group(0) @binding(1) var coverage_radius: texture_2d<u32>;
@group(0) @binding(2) var background: texture_2d<f32>;
struct Optics { inv_proj: mat4x4f, lens: vec4f }
@group(1) @binding(0) var<uniform> optics: Optics;

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0, 1);
}

// RGB9E5, matching blend_pack in object.wgsl.
fn colour(p: vec2i, index: u32) -> vec3f {
    let word = textureLoad(light, p, 0)[index];
    let rgb = vec3u(word, word >> 9u, word >> 18u) & vec3u(511u);
    return vec3f(rgb) * exp2(f32(word >> 27u) - 24.0);
}

fn radii(p: vec2i) -> vec3f {
    let packed = textureLoad(coverage_radius, p, 0);
    return vec3f(unpack2x16float(packed.x).y, unpack2x16float(packed.y).y, unpack2x16float(packed.w).y);
}

fn disc(index: u32, p: vec2i, radius: f32) -> vec4f {
    if (radius < 0.75) { return vec4f(0); }
    let extent = vec2i(textureDimensions(light)) - 1;
    let count = u32(clamp(ceil(radius * 2.5), 16.0, 80.0));
    var sum = vec4f(0);
    var weight = 0.0;
    var ray = vec2f(1, 0);
    // Equal areas on a spiral, without a permanent unblurred centre tap.
    for (var i = 0u; i < count; i++) {
        let distance = radius * sqrt((f32(i) + 0.5) / f32(count));
        let q = clamp(p + vec2i(round(ray * distance)), vec2i(0), extent);
        ray = vec2f(dot(ray, vec2f(-0.7373689, -0.6754903)), dot(ray, vec2f(0.6754903, -0.7373689)));
        let tap = unpack2x16float(textureLoad(coverage_radius, q, 0)[index]);
        let w = select(clamp(tap.y - distance + 0.5, 0.0, 1.0), 1.0, tap.y < 0.75);
        sum += vec4f(colour(q, index), tap.x) * w;
        weight += w;
    }
    return sum / max(1.0, weight);
}

fn over(top: vec4f, base: vec4f) -> vec4f {
    return vec4f(top.rgb, 0.0) + base * (1.0 - top.a);
}

@fragment fn composite(@builtin(position) clip: vec4f) -> @location(0) vec4f {
    let p = vec2i(clip.xy);
    let extent = vec2i(textureDimensions(light)) - 1;
    let center = radii(p);
    var reach = center;
    // Find circles that reach transparent holes and silhouettes. Never
    // borrow an opaque pixel's distance to decide if a layer is sharp.
    for (var level = 0u; level < 8u; level++) {
        let r = 1i << level;
        if (r > i32(ceil(optics.lens.w))) { break; }
        let stepSize = vec2i(r, 0);
        let a = max(radii(clamp(p + stepSize, vec2i(0), extent)), radii(clamp(p - stepSize, vec2i(0), extent)));
        let b = max(radii(clamp(p + stepSize.yx, vec2i(0), extent)), radii(clamp(p - stepSize.yx, vec2i(0), extent)));
        let around = max(a, b);
        reach = max(reach, select(vec3f(0), around, around >= vec3f(f32(r))));
    }
    let radius = select(reach, center, center >= vec3f(0.75));
    let sharp = vec4f(colour(p, 2u), unpack2x16float(textureLoad(coverage_radius, p, 0).z).x);
    let far = over(disc(0u, p, radius.x), textureLoad(background, p, 0));
    let rear = over(disc(1u, p, radius.y), far);
    return over(disc(3u, p, radius.z), over(sharp, rear));
}
