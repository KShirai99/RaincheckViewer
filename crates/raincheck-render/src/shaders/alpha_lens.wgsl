// Sample each plane independently. The color and its coverage are already
// premultiplied. Uncovered samples contribute zero to both, never the sky.
@group(0) @binding(0) var back: texture_2d<f32>;
@group(0) @binding(1) var focus: texture_2d<f32>;
@group(0) @binding(2) var front: texture_2d<f32>;
@group(0) @binding(3) var sizes: texture_2d<f32>;
@group(0) @binding(4) var background: texture_2d<f32>;
struct Optics { inv_proj:mat4x4f, lens:vec4f }
@group(1) @binding(0) var<uniform> optics: Optics;
@vertex fn vertex(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    return vec4f(vec2f(f32((i<<1u)&2u),f32(i&2u))*2.0-1.0,0,1);
}
fn disc(layer:texture_2d<f32>,index:u32,p:vec2i,radius:f32)->vec4f {
    if(radius<0.75){return vec4f(0);}
    let extent=vec2i(textureDimensions(layer))-1;
    let count=u32(clamp(ceil(radius*2.5),16.0,80.0));
    var sum=vec4f(0);
    var weight=0.0;
    var ray=vec2f(1,0);
    // Equal areas on a spiral, without a permanent unblurred centre tap.
    for(var i=0u; i<count; i++){
        let distance=radius*sqrt((f32(i)+0.5)/f32(count));
        let q=clamp(p+vec2i(round(ray*distance)),vec2i(0),extent);
        ray=vec2f(dot(ray,vec2f(-0.7373689,-0.6754903)),dot(ray,vec2f(0.6754903,-0.7373689)));
        let size=textureLoad(sizes,q,0)[index];
        let w=select(clamp(size-distance+0.5,0.0,1.0),1.0,size<0.75);
        sum+=textureLoad(layer,q,0)*w;
        weight+=w;
    }
    return sum/max(1.0,weight);
}
fn over(top:vec4f,base:vec4f)->vec4f {
    return vec4f(top.rgb,0.0)+base*(1.0-top.a);
}
@fragment fn composite(@builtin(position) clip:vec4f)->@location(0) vec4f {
    let p=vec2i(clip.xy);
    let extent=vec2i(textureDimensions(sizes))-1;
    let center=textureLoad(sizes,p,0).xy;
    var reach=center;
    // Find circles that reach transparent holes and silhouettes. Never
    // borrow an opaque pixel's distance to decide if a layer is sharp.
    for (var level = 0u; level < 8u; level++) {
        let r = 1i << level;
        if (r > i32(ceil(optics.lens.w))) { break; }
        let stepSize=vec2i(r,0);
        let a=max(textureLoad(sizes,clamp(p+stepSize,vec2i(0),extent),0).xy,
                  textureLoad(sizes,clamp(p-stepSize,vec2i(0),extent),0).xy);
        let b=max(textureLoad(sizes,clamp(p+stepSize.yx,vec2i(0),extent),0).xy,
                  textureLoad(sizes,clamp(p-stepSize.yx,vec2i(0),extent),0).xy);
        let around=max(a,b);
        reach=max(reach,select(vec2f(0),around,around>=vec2f(f32(r))));
    }
    let radius=select(reach,center,center>vec2f(0.75));
    let layer=over(disc(back,0u,p,radius.x),textureLoad(background,p,0));
    return over(disc(front,1u,p,radius.y),over(textureLoad(focus,p,0),layer));
}
