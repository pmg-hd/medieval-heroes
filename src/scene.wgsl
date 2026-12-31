struct Frame {
    clip: mat4x4f,
    inverse: mat4x4f,
    sun: mat4x4f,
    previous: mat4x4f,
    eye: vec4f,
    scene: vec4f,
    post: vec4f,
    displacement: array<vec4f,32>,
    lights: array<vec4f,16>,
};
@group(0) @binding(0) var<uniform> u: Frame;
@group(0) @binding(1) var tracks: texture_2d<f32>;
@group(0) @binding(2) var wardrobe: texture_2d<f32>;
@group(0) @binding(3) var fabric: sampler;
@group(1) @binding(0) var shadow: texture_depth_2d;
@group(1) @binding(1) var comparison: sampler_comparison;
const light = vec3f(-0.4583,0.8148,0.3565);

struct Surface {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) n: vec3f,
    @location(2) c: vec3f,
    @location(3) @interpolate(flat) mat: f32,
};
struct Point {
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) c: vec3f,
    @location(3) m: f32,
};

fn track(p: vec3f) -> vec4f {
    return textureLoad(tracks, vec2i((p.xz+vec2f(176,120))*2.), 0);
}
fn vertex_data(v: Point) -> Surface {
    var p=v.p;
    var c=v.c;
    let m=i32(v.m)%16;
    let t=u.eye.w;
    let gust=sin(0.32*p.x+0.16*p.z-2.15*t);
    let wind=sin(p.x*0.81+p.z*0.54+t*2.4)*0.65+sin(p.z*1.64+t*3.3)*0.35;
    if m==5 {
        let f=fract(v.m);
        let tr=track(p);
        let flat=max(tr.r,tr.g);
        p.x+=f*(0.052+0.103*wind+0.13*gust+flat*0.19);
        p.z+=f*(0.03*wind+flat*0.08);
        p.y-=f*(flat*0.32+tr.a*0.57);
        p.x+=f*tr.a*0.21;
        c=mix(c,vec3f(0.22,0.15,0.14),tr.g)+vec3f(0.83,0.24,0.04)*tr.b;
    }
    if m==6 {
        p.y+=sin(t+p.z*2.5+p.x*0.7)*0.018;
    }
    if m==7 {p.x+=wind*0.085+0.17*gust;p.z+=0.094*gust;}
    if m==8 {
        let k=fract(v.m);
        p.z+=k*0.24*sin(p.x*4.+p.y*1.5+t*4.);
        p.y+=k*0.079*wind;
    }
    return Surface(u.clip*vec4f(p,1),p,v.n,c,v.m);
}
@vertex fn vs(v:Point)->Surface {return vertex_data(v);}
@vertex fn depth(v:Point)->@builtin(position) vec4f {
    if v.m==11. || (v.m>=3.5 && v.m<4.) {return vec4f(0.,0.,-1.,1.);}
    return u.sun*vec4f(vertex_data(v).world,1.);
}
fn hash(p:vec2f)->f32{
    var h=fract(p.xyx*vec3f(0.1031,0.1030,0.0973));
    h+=dot(h,h.yzx+33.33);
    return fract((h.x+h.y)*h.z);
}
fn noise(p:vec2f)->f32{
    let cell=floor(p);let a=fract(p);let w=a*a*(3.-2.*a);
    return mix(mix(hash(cell),hash(cell+vec2f(1,0)),w.x),mix(hash(cell+vec2f(0,1)),hash(cell+1.),w.x),w.y);
}
fn cloud(p:vec2f)->f32 {return noise(p)*0.54+noise(p*2.2)*0.26+noise(p*5.)*0.13+noise(p*11.)*0.07;}
fn visibility(pos:vec3f, n:vec3f)->f32 {
    let coord=u.sun*vec4f(pos+n*0.029,1.);
    let uv=coord.xy*vec2f(0.5,-0.5)+0.5;
    let edge=max(abs(coord.x),abs(coord.y));
    if u.scene.x<0.5 || edge>=1. {return 1.;}
    let d=coord.z-0.00038;
    let fade=smoothstep(0.85,1.,edge);
    let step=0.62/vec2f(textureDimensions(shadow));
    var sum=0.;
    for (var i=0;i<4;i++) {
        let offset=vec2f(f32(i&1),f32(i>>1))*2.-1.;
        sum+=textureSampleCompareLevel(shadow,comparison,uv+step*offset,d);
    }
    return mix(sum*0.25,1.,fade);
}
fn mist()->vec3f{return mix(vec3f(0.735,0.86,0.97),vec3f(1.,0.843,0.75),u.scene.y);}
@fragment fn frag(v:Surface)->@location(0) vec4f {
    let m=i32(v.mat)%16;
    let t=u.eye.w;
    let ddx=dpdx(v.c.xy);
    let ddy=dpdy(v.c.xy);
    if m==3 && fract(v.mat)>0.87 {
        let n=normalize(v.n);
        let edge=abs(dot(n,normalize(u.eye.xyz-v.world)));
        let heat=select(-1.,1.,v.c.r>0.7);
        let bands=sin(n.y*16.+2.2*sin(n.x*7.+n.z*3.+heat*t*2.)+heat*t*3.);
        let shimmer=0.5+0.5*sin(n.x*9.+n.z*8.+t*4.);
        if edge>0.24 && (edge>0.54 || bands<0.95) {discard;}
        return vec4f(mix(v.c,vec3f(1.),0.65*pow(1.-edge,6.))*(0.74+0.33*shimmer),0.);
    }
    if m==11 {
        let uv=v.n.xy;
        let drift=t*2.9+v.n.z;
        let stream=vec2f(uv.x*3.1+v.n.z,uv.y*2.15-drift);
        let turbulence=0.67*noise(stream)+0.33*noise(stream*2.3);
        let x=abs(uv.x+0.24*sin(uv.y*6.-drift*1.4)*uv.y);
        let fire=0.84-uv.y-0.91*x+(turbulence-0.5)*1.08;
        if fire<0. || x>0.96 || uv.y>0.97 {discard;}
        let orange=mix(vec3f(0.99,0.22,0.025),vec3f(1.,0.66,0.05),smoothstep(0.04,0.32,fire));
        let core=mix(orange,vec3f(1.,0.97,0.65),smoothstep(0.35,0.73,fire));
        return vec4f(core,0.);
    }
    let p=v.world;
    let eye=u.eye.xyz-p;
    let dist=length(eye);
    let dir=eye/dist;
    var n=normalize(v.n+vec3f(0.000001));
    if m==5 || m==7 {n=normalize(n*0.38+vec3f(0.,0.82,0.));}
    if m==9 && n.y<0. {n=-n;}
    let vis=visibility(p,n);
    let diffuse=dot(n,light);
    let facing=max(dot(n,dir),0.);
    let rim=pow(1.-facing,3.);
    let gloss=max(dot(n,normalize(light+dir)),0.);
    let ndl=0.42*smoothstep(-0.14,0.02,diffuse)+0.58*max(0.,diffuse);
    var base=v.c;
    if m==9 {
        let variation=noise(p.xz*1.8)*0.13+noise(p.xz*9.)*0.083+noise(p.xz*0.18)*0.13;
        base*=0.835+variation;
        let tr=track(p);
        let fissure=abs(noise(p.xz*3.8)-0.44);
        let heat=(1.-smoothstep(0.01,0.07,fissure))*0.63+0.3*noise(p.xz*2.+t);
        base=mix(base,vec3f(0.2,0.12,0.12),tr.g*0.81)+vec3f(0.92,0.23,0.01)*tr.b*heat;
    }
    if m==10 {base*=0.87+0.17*noise((p.xz+p.yy)*2.)+0.09*noise(p.xy*17.);}
    let sun=mix(vec3f(1.,0.97,0.85),vec3f(1.,0.8,0.6),u.scene.y);
    let ambient=vec3f(0.54,0.59,0.74)*(0.92+0.15*n.y);
    var col=base*(ambient+sun*0.43*ndl*vis);
    // Hero batch packs UV + palette index into the vertex colour.
    if m>=12 {
        let tex=textureSampleGrad(wardrobe,fabric,v.c.xy,ddx*0.75,ddy*0.75);
        if tex.a<0.45 {discard;}
        let index=i32(round(v.c.z*8.));
        let tint=array<vec3f,8>(
            vec3f(1.04,1.02,1.),vec3f(1.,0.936,0.895),vec3f(0.9,0.735,0.65),
            vec3f(0.66,0.495,0.44),vec3f(0.46,0.328,0.32),vec3f(1.),vec3f(0.20,0.13,0.25),vec3f(0.14,0.12,0.25));
        let iris=array<vec3f,5>(vec3f(0.14,0.91,0.81),vec3f(0.23,0.57,1.),vec3f(1.,0.63,0.1),vec3f(0.77,0.34,1.),vec3f(0.75,0.31,0.19));
        let hair=array<vec3f,8>(vec3f(0.59,0.24,0.23),vec3f(0.83,0.93,1.08),vec3f(1.,0.76,0.43),vec3f(0.97,0.34,0.18),
            vec3f(0.23,0.19,0.29),vec3f(0.37,0.51,0.78),vec3f(1.,0.89,0.68),vec3f(0.8,0.28,0.16));
        let ramp=smoothstep(-0.17,0.03,diffuse);
        let cel=vec3f(0.76,0.72,0.85)+vec3f(0.27,0.26,0.17)*ramp;
        if m==12 {
            col=tex.rgb*tint[index];
            if index<5 {col*=vec3f(0.92,0.81,0.88)+vec3f(0.104,0.18,0.11)*smoothstep(-0.44,0.03,diffuse);}
        }
        if m==13 {
            let l=max(tex.r,max(tex.b,tex.g));
            col=iris[index]*pow(l,1.35)+vec3f(0.075,0.032,0.108)*(1.-l)+0.18*tex.bgr*tex.b;
        }
        if m==14 {
            let value=pow(max(tex.r*4.9,0.001),0.74);
            let fibers=vec3f(0.92,0.93,1.)*clamp(value,0.06,1.09);
            let streak=sin(640.*v.c.x+3.*sin(1600.*v.c.x));
            let band=1.-smoothstep(0.04,0.19,abs(n.y-0.42+0.038*streak));
            let edge=pow(1.-abs(dot(n,dir)),3.);
            let spec=(0.18*band+0.29*pow(gloss,23.))*(0.65+0.35*vis);
            col=hair[index]*fibers*cel*(0.94+0.10*ramp+0.024*streak)+vec3f(0.91,0.93,1.)*spec+edge*0.094;
            col*=0.72+0.28*smoothstep(0.015,0.2,abs(dot(n,dir)));
        }
        if m==15 {
            let blue=smoothstep(0.04,0.22,tex.b-tex.r);
            var silk=tex.rgb;
            if index==0 {silk=mix(silk,tex.bgr*vec3f(0.92,0.74,0.85),blue);}
            if index==2 {silk=mix(silk,vec3f(0.63,0.52,0.73)+0.42*tex.rgb,blue);}
            if index==3 {silk=mix(silk,tex.brg*vec3f(1.2,1.18,0.71),blue);}
            if index==4 {silk=mix(silk,tex.bgr*vec3f(1.12,0.90,0.77),blue);}
            let gold=smoothstep(0.08,0.28,tex.r-tex.b);
            col=silk*cel*(0.85+0.15*vis)+gold*sun*pow(gloss,18.)*0.55;
        }
    }
    if m==1 {
        let strand=sin(58.*n.x+24.*n.z+9.*n.y);
        let band=abs(n.y-0.44+0.034*strand);
        let ribbon=1.-smoothstep(0.016,0.155,band);
        let small=1.-smoothstep(0.,0.042,abs(n.y-0.23-0.018*strand));
        col*=0.965+0.035*strand;
        col+=0.15*rim+vec3f(1.,0.86,0.81)*(ribbon*0.28+small*0.065+pow(gloss,18.)*0.22)*vis;
        col*=0.76+0.24*smoothstep(0.025,0.24,facing);
    }
    if m==2 {col+=vec3f(0.4,0.62,0.82)*rim*0.56+sun*(pow(gloss,35.)*0.75+pow(gloss,7.)*0.18)*vis;}
    if m==3 {
        col=base*1.12+0.05;
        if fract(v.mat)>=0.49 {
            let hot = fract(v.mat)>0.60;
            let uv=n.xy+n.zz*vec2f(0.47,0.73);
            let swirl=noise(uv*3.5+vec2f(0.92,-2.14)*t);
            let veins=abs(0.5-noise(uv*5.7+swirl*1.48+t));
            let pulse=0.68+0.19*sin(11.*t);
            let frost=mix(vec3f(0.04,0.32,1.),vec3f(0.17,0.97,1.),swirl);
            let ember=mix(vec3f(0.95,0.08,0.009),vec3f(1.,0.75,0.05),swirl);
            col=select(frost,ember,hot)+pow(facing,6.)*pulse+0.55*rim;
            col+=vec3f(0.65,0.89,1.)*(1.-smoothstep(0.,0.068,veins));
        }
    }
    if m==4 {col=base*(vec3f(0.90,0.79,0.81)+sun*0.21*smoothstep(-0.25,0.08,diffuse)*vis)+rim*0.056;}
    if m==6 {
        let r=noise(p.xz*vec2f(1.,4.)+t*0.74)+noise(p.xz*vec2f(3.,8.)-t*0.36)*0.5;
        let fresnel=pow(1.-abs(dir.y),3.);
        col=mix(base,vec3f(0.64,0.9,1.),fresnel*0.82)*(0.76+vis*0.28);
        col+=smoothstep(1.16,1.27,r)*0.63+0.045*sin(15.*r);
    }
    if m!=3 {
        for(var j=0;j<16;j+=2){
            let emitter=u.lights[j];
            if emitter.w<=0. {break;}
            let offset=emitter.xyz-p;
            let dd=dot(offset,offset);
            if dd<emitter.w {
                let energy=u.lights[j+1].xyz;
                let reflected=clamp(dot(n,offset)*inverseSqrt(max(0.001,dd)),0.,1.);
                let falloff=1.-dd/emitter.w;
                col+=energy*falloff*falloff*(0.31+0.69*reflected)*(1.12-0.59*col);
            }
        }
    }
    let fog=1.-exp(-pow(dist*abs(u.scene.z),1.67));
    // Scene alpha is reserved for a motion ID. Environment geometry uses 0.
    return vec4f(mix(col,mist(),fog*0.96),floor(v.mat/16.)/255.);
}

@vertex fn full(@builtin(vertex_index) idx:u32)->@builtin(position) vec4f{
    return vec4f(f32(idx&1u)*4.-1., f32(idx>>1u)*4.-1.,1.,1.);
}
@fragment fn sky(@builtin(position) pos:vec4f)->@location(0) vec4f{
    let uv=pos.xy/u.post.xy;
    let ray=u.inverse*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),1.,1.);
    let d=normalize(ray.xyz/ray.w-u.eye.xyz);
    let h=clamp(d.y,0.,1.);
    let zenith=mix(vec3f(0.12,0.49,0.9),vec3f(0.33,0.4,0.75),u.scene.y);
    var color=mix(mist(),zenith,smoothstep(0.,0.78,pow(h,0.65)));
    let q=d.xz/(h+0.085)*1.5+vec2f(u.eye.w*0.008,0.);
    let clouds=smoothstep(0.47,0.69,cloud(q))*smoothstep(0.,0.16,h);
    color=mix(color,mix(mist(),vec3f(1.,0.98,0.95),cloud(q+0.07)),clouds);
    let sun=max(0.,dot(d,light));
    color+=vec3f(1.,0.86,0.52)*(pow(sun,14.)*0.31+pow(sun,488.)*0.85);
    return vec4f(color,0.);
}
