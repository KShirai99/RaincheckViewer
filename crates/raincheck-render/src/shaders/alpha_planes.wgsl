// Exact transparency keeps the upper 16 mantissa bits of reverse Z
// and uses three low bits for tie breaking. Undo that packing before
// applying the same circle of confusion as the opaque lens.
struct Optics { inv_proj:mat4x4f, lens:vec4f }
@group(1) @binding(0) var<uniform> optics: Optics;
var<private> chosen:i32;
var<private> circle:f32;
fn keep_place(place:u32)->bool {
    let depth=bitcast<f32>((((place>>19u)+96u)<<23u)|(((place>>3u)&65535u)<<7u));
    let v=optics.inv_proj*vec4f(0,0,depth,1);
    let z=max(0.001,-v.z/max(1e-10,v.w));
    let l=optics.lens;
    let c=lens_circle(z,l.x,l.y,l.z,l.w);
    let band=select(select(0,-1,c < -0.75),1,c>0.75);
    if (band!=chosen) {return false;}
    circle=max(circle,abs(c));
    return true;
}
@vertex fn vertex(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    return vec4f(vec2f(f32((i<<1u)&2u),f32(i&2u))*2.0-1.0,0,1);
}
struct Planes {
    @location(0) back:vec4f,
    @location(1) focus:vec4f,
    @location(2) front:vec4f,
    @location(3) sizes:vec4f,
}
fn plane(clip:vec4f,zone:i32)->vec4f {
    chosen=zone;
    circle=0.0;
    let p=blend_compose(clip,true);
    return vec4f(p.light,1.0-p.through);
}
@fragment fn split(@builtin(position) clip:vec4f)->Planes {
    let back=plane(clip,-1);
    let far=circle;
    let focus=plane(clip,0);
    let front=plane(clip,1);
    return Planes(back,focus,front,vec4f(far,circle,0,0));
}
