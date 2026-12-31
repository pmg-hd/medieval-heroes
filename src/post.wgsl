struct Frame {
    clip: mat4x4f, inverse: mat4x4f, sun: mat4x4f, previous: mat4x4f,
    eye: vec4f, scene: vec4f, post: vec4f,
    displacement: array<vec4f,32>,
};
@group(0) @binding(0) var<uniform> u: Frame;
@group(0) @binding(1) var current: texture_2d<f32>;
@group(0) @binding(2) var previous: texture_2d<f32>;
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var linear_filter: sampler;

struct Screen { @builtin(position) p:vec4f, @location(0) uv:vec2f };
@vertex fn vs(@builtin(vertex_index) i:u32)->Screen{
    let p=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);
    return Screen(vec4f(p,0.,1.),p*vec2f(0.5,-0.5)+0.5);
}
fn read_color(uv:vec2f)->vec3f {return textureSampleLevel(current,linear_filter,uv,0.).rgb;}
fn old(uv:vec2f)->vec3f {return textureSampleLevel(previous,linear_filter,uv,0.).rgb;}
fn luma(c:vec3f)->f32{return dot(c,vec3f(0.299,0.587,0.114));}

// Reproject visible world points into the previous frame. The half-step
// predictor is corrected with a second depth lookup at the estimated endpoint.
fn motion(uv:vec2f)->vec2f {
    let at=vec2i(clamp(uv*u.post.xy,vec2f(0.),u.post.xy-1.));
    let z=textureLoad(depth,at,0);
    let world=u.inverse*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    let actor=u32(round(textureLoad(current,at,0).a*255.));
    let h=u.previous*(world+u.displacement[min(actor,31u)]*world.w);
    let last=(h.xy/max(h.w,0.001))*vec2f(0.5,-0.5)+0.5;
    return clamp(last-uv,vec2f(-0.16),vec2f(0.16));
}
fn filtered(uv:vec2f)->vec3f {
    let c=read_color(uv);
    if u.post.z%2.<0.5 {return c;}
    let px=1./u.post.xy;
    let n=read_color(uv-vec2f(0.,px.y));let s=read_color(uv+vec2f(0.,px.y));
    let e=read_color(uv+vec2f(px.x,0.));let w=read_color(uv-vec2f(px.x,0.));
    let grad=vec2f(luma(e-w),luma(s-n));
    let tangent=normalize(vec2f(-grad.y,grad.x)+0.00001);
    let a=read_color(uv+px*tangent*0.65);let b=read_color(uv-px*tangent*0.65);
    return mix(c,(a+b)*0.37+(n+s+e+w)*0.065,smoothstep(0.035,0.23,length(grad)));
}
@fragment fn fs(f:Screen)->@location(0) vec4f {
    var uv=f.uv;
    var color:vec3f;
    if u.post.w>0.5 {
        let velocity=motion(uv-0.5*motion(uv));
        let a=uv-velocity*0.5;
        let b=uv+velocity*0.5;
        let now=filtered(a);
        let before=old(b);
        // Prefer the newer sample near silhouettes and newly exposed pixels.
        let mismatch=length(now-before);
        let weight=0.5*(1.-smoothstep(0.12,0.42,mismatch));
        color=mix(now,before,weight);
        if any(min(a,b)<vec2f(0.)) || any(max(a,b)>vec2f(1.)) {color=filtered(uv);}
    } else { color=filtered(uv); }
    // A short, depth-aware disk blur keeps the dressing-room backdrop soft.
    if u.scene.z<0. {
        let pixel=vec2i(clamp(uv*u.post.xy,vec2f(0.),u.post.xy-1.));
        let z=textureLoad(depth,pixel,0);
        let amount=smoothstep(0.991,0.997,z);
        if amount>0.01 {
            var blurred=color;
            for(var i=1;i<=16;i++) {
                let phi=f32(i)*2.39996;
                let offset=vec2f(cos(phi),sin(phi))*sqrt(f32(i))*0.0018/u.post.xy*u.post.y;
                blurred+=read_color(uv+offset*amount);
            }
            color=mix(color,blurred/17.,amount);
            color=mix(color,vec3f(0.44,0.61,0.77),amount*0.14);
        }
    }
    // The ID texture doubles as a silhouette mask. Darken the inside
    // contour without adding lines across an animated face.
    let at=vec2i(clamp(uv*u.post.xy,vec2f(1.),u.post.xy-2.));
    let id=textureLoad(current,at,0).a;
    if id>0. {
        let x=vec2i(1,0);
        let y=vec2i(0,1);
        let near=vec4f(textureLoad(current,at+x,0).a,textureLoad(current,at-x,0).a,
            textureLoad(current,at+y,0).a,textureLoad(current,at-y,0).a);
        if any(near!=vec4f(id)) {color=mix(color,vec3f(0.085,0.065,0.14),0.44);}
    }
    let d=uv-0.5;
    color*=u.scene.w*(1.035-0.29*dot(d,d));
    color=mix(vec3f(luma(color)),color,1.075);
    if u.post.z>1.5 {color=pow(max(color,vec3f(0.)),vec3f(2.2));}
    return vec4f(color,1.);
}
