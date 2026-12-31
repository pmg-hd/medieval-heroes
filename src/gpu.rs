use crate::{Settings, scene::View};
use egui_wgpu::{Renderer, ScreenDescriptor};
use glam::{Mat4, Vec3};
use medieval_heroes::mesh::{Mesh, Vertex};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame {
    clip: [[f32; 4]; 4],
    inverse: [[f32; 4]; 4],
    sun: [[f32; 4]; 4],
    previous: [[f32; 4]; 4],
    eye: [f32; 4],
    scene: [f32; 4],
    post: [f32; 4],
    displacement: [[f32; 4]; 32],
    lights: [[f32; 4]; 16],
}
struct Batch {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}
impl Batch {
    fn new(d: &Device) -> Self {
        Self {
            vertices: buffer(d, 4, BufferUsages::VERTEX),
            indices: buffer(d, 4, BufferUsages::INDEX),
            count: 0,
        }
    }
    fn upload(&mut self, d: &Device, q: &Queue, m: &Mesh) {
        self.count = m.indices.len() as u32;
        for (b, data) in [
            (&mut self.vertices, bytemuck::cast_slice(&m.vertices)),
            (&mut self.indices, bytemuck::cast_slice(&m.indices)),
        ] {
            if data.len() as u64 > b.size() {
                *b = buffer(d, (data.len() + data.len() / 8 + 4) as u64, b.usage());
            }
            if !data.is_empty() {
                q.write_buffer(b, 0, data);
            }
        }
    }
    fn draw(&self, pass: &mut RenderPass) {
        if self.count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}
fn buffer(d: &Device, size: u64, usage: BufferUsages) -> Buffer {
    d.create_buffer(&BufferDescriptor {
        label: None,
        size: size.next_multiple_of(4),
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
fn texture(d: &Device, w: u32, h: u32, format: TextureFormat) -> Texture {
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING
            | TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::COPY_DST,
        view_formats: &[],
    })
}
fn bind(d: &Device, layout: &BindGroupLayout, resources: &[BindingResource]) -> BindGroup {
    let entries: Vec<_> = resources
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, resource)| BindGroupEntry {
            binding: i as u32,
            resource,
        })
        .collect();
    d.create_bind_group(&BindGroupDescriptor {
        layout,
        label: None,
        entries: &entries,
    })
}
const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
struct Targets {
    size: (u32, u32),
    scene: [TextureView; 2],
    depth: TextureView,
    post: [BindGroup; 2],
}
impl Targets {
    fn new(d: &Device, size: (u32, u32), uniform: &Buffer, post: &RenderPipeline) -> Self {
        let scene =
            [(); 2].map(|_| texture(d, size.0, size.1, COLOR).create_view(&Default::default()));
        let depth = texture(d, size.0, size.1, DEPTH).create_view(&Default::default());
        let sample = d.create_sampler(&SamplerDescriptor {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let post = [0, 1].map(|i| {
            bind(
                d,
                &post.get_bind_group_layout(0),
                &[
                    uniform.as_entire_binding(),
                    BindingResource::TextureView(&scene[i]),
                    BindingResource::TextureView(&scene[1 - i]),
                    BindingResource::TextureView(&depth),
                    BindingResource::Sampler(&sample),
                ],
            )
        });
        Self {
            size,
            scene,
            depth,
            post,
        }
    }
}
pub struct Gpu<'a> {
    surface: Surface<'a>,
    d: Device,
    q: Queue,
    cfg: SurfaceConfiguration,
    main: RenderPipeline,
    sky: RenderPipeline,
    shadow: RenderPipeline,
    post: RenderPipeline,
    uniform: Buffer,
    tracks: Texture,
    global: BindGroup,
    lighting: BindGroup,
    sun: TextureView,
    targets: Targets,
    previous: Option<Mat4>,
    centers: [Vec3; 32],
    index: usize,
    scenery: Batch,
    actors: Batch,
    gui: Renderer,
    pub adapter: String,
    pub triangles: u32,
    pub pending: bool,
}
/// Pre-filter the embedded costume atlas once. Encoding is the same display
/// RGB space as the authored mesh colors used by the toon lighting pass.
fn hero_atlas(d: &Device, q: &Queue, mut image: image::RgbaImage) -> TextureView {
    let mut size = image.width();
    let levels = 6;
    let texture = d.create_texture(&TextureDescriptor {
        label: Some("Hero materials"),
        size: Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for level in 0..levels {
        q.write_texture(
            TexelCopyTextureInfo {
                mip_level: level,
                ..texture.as_image_copy()
            },
            &image,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size),
                rows_per_image: None,
            },
            Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );
        if level + 1 < levels {
            size /= 2;
            image = image::imageops::thumbnail(&image, size, size);
        }
    }
    texture.create_view(&Default::default())
}
impl<'a> Gpu<'a> {
    pub fn new(
        w: &'a sdl3::video::Window,
        atlas: image::RgbaImage,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let instance = Instance::new(&InstanceDescriptor::default());
        let surface = instance.create_surface(w.as_window_handles()?)?;
        let a = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or("No compatible 3D adapter")?;
        let adapter = format!("{} · {:?}", a.get_info().name, a.get_info().backend);
        eprintln!("{adapter}");
        let (d, q) = pollster::block_on(a.request_device(&DeviceDescriptor::default(), None))?;
        let (width, height) = w.size_in_pixels();
        let mut cfg = surface
            .get_default_config(&a, width, height)
            .ok_or("Unsupported window format")?;
        let caps = surface.get_capabilities(&a);
        if let Some(&fmt) = caps
            .formats
            .iter()
            .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
        {
            cfg.format = fmt;
        }
        cfg.usage |= caps.usages & TextureUsages::COPY_SRC;
        cfg.present_mode = PresentMode::AutoVsync;
        surface.configure(&d, &cfg);
        let gui = Renderer::new(&d, cfg.format, None, 1, true);
        let shader = d.create_shader_module(include_wgsl!("scene.wgsl"));
        let screen = d.create_shader_module(include_wgsl!("post.wgsl"));
        let uniform = buffer(
            &d,
            std::mem::size_of::<Frame>() as u64,
            BufferUsages::UNIFORM,
        );
        let tracks = texture(&d, 576, 240, COLOR);
        let materials = hero_atlas(&d, &q, atlas);
        let linear = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        let sun = texture(&d, 2048, 2048, DEPTH).create_view(&Default::default());
        let comparison = d.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let layout = |types: &[BindingType]| {
            d.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &types
                    .iter()
                    .enumerate()
                    .map(|(i, ty)| BindGroupLayoutEntry {
                        binding: i as u32,
                        visibility: ShaderStages::VERTEX_FRAGMENT,
                        ty: *ty,
                        count: None,
                    })
                    .collect::<Vec<_>>(),
            })
        };
        let tex = |sample_type| BindingType::Texture {
            sample_type,
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        };
        let frame_layout = layout(&[
            BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            tex(TextureSampleType::Float { filterable: false }),
            tex(TextureSampleType::Float { filterable: true }),
            BindingType::Sampler(SamplerBindingType::Filtering),
        ]);
        let lighting_layout = layout(&[
            tex(TextureSampleType::Depth),
            BindingType::Sampler(SamplerBindingType::Comparison),
        ]);
        let global = bind(
            &d,
            &frame_layout,
            &[
                uniform.as_entire_binding(),
                BindingResource::TextureView(&tracks.create_view(&Default::default())),
                BindingResource::TextureView(&materials),
                BindingResource::Sampler(&linear),
            ],
        );
        let lighting = bind(
            &d,
            &lighting_layout,
            &[
                BindingResource::TextureView(&sun),
                BindingResource::Sampler(&comparison),
            ],
        );
        let pipeline_layout = |groups: &[&BindGroupLayout]| {
            d.create_pipeline_layout(&PipelineLayoutDescriptor {
                bind_group_layouts: groups,
                push_constant_ranges: &[],
                label: None,
            })
        };
        let bare = pipeline_layout(&[&frame_layout]);
        let lit = pipeline_layout(&[&frame_layout, &lighting_layout]);
        let pipeline = |module: &ShaderModule,
                        layout: Option<&PipelineLayout>,
                        vs: &str,
                        fs: Option<&str>,
                        fmt: TextureFormat,
                        geo: bool,
                        z: bool| {
            let inputs = [VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32],
            }];
            let targets = [Some(fmt.into())];
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout,
                vertex: VertexState {
                    module,
                    entry_point: Some(vs),
                    buffers: if geo { &inputs } else { &[] },
                    compilation_options: Default::default(),
                },
                fragment: fs.map(|name| FragmentState {
                    module,
                    entry_point: Some(name),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: z.then_some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: geo,
                    depth_compare: CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: if fs.is_none() {
                        DepthBiasState {
                            constant: 2,
                            slope_scale: 1.6,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let main = pipeline(&shader, Some(&lit), "vs", Some("frag"), COLOR, true, true);
        let shadow = pipeline(&shader, Some(&bare), "depth", None, COLOR, true, true);
        let sky = pipeline(
            &shader,
            Some(&bare),
            "full",
            Some("sky"),
            COLOR,
            false,
            true,
        );
        let post = pipeline(&screen, None, "vs", Some("fs"), cfg.format, false, false);
        let targets = Targets::new(&d, (width, height), &uniform, &post);
        let scenery = Batch::new(&d);
        let actors = Batch::new(&d);
        Ok(Self {
            d,
            q,
            surface,
            cfg,
            main,
            shadow,
            sky,
            post,
            gui,
            uniform,
            tracks,
            global,
            lighting,
            sun,
            targets,
            scenery,
            actors,
            adapter,
            triangles: 0,
            previous: None,
            centers: [Vec3::ZERO; 32],
            index: 0,
            pending: false,
        })
    }
    pub fn map(&mut self, m: &Mesh) {
        self.scenery.upload(&self.d, &self.q, m);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.pending = false;
        self.previous = None;
    }
    pub fn resize(&mut self, (w, h): (u32, u32), s: &Settings) {
        let mode = if s.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        if (self.cfg.width, self.cfg.height, self.cfg.present_mode) != (w, h, mode) {
            self.cfg.width = w;
            self.cfg.height = h;
            self.cfg.present_mode = mode;
            self.surface.configure(&self.d, &self.cfg);
            self.reset();
        }
        let size = ((w * s.scale / 100).max(1), (h * s.scale / 100).max(1));
        if size != self.targets.size {
            self.targets = Targets::new(&self.d, size, &self.uniform, &self.post);
            self.reset();
        }
    }
    fn render_scene(
        &mut self,
        e: &mut CommandEncoder,
        v: &View,
        s: &Settings,
        actors: &Mesh,
        tracks: &[u8],
        fg: bool,
    ) -> bool {
        let (width, height) = self.targets.size;
        let render = !self.pending || !fg;
        let mid = render && fg && self.previous.is_some();
        let focus = v.focus;
        let radius = if v.preview { 6. } else { 38. };
        let sun = Mat4::orthographic_rh(-radius, radius, -radius, radius, 0.5, 200.)
            * Mat4::look_at_rh(focus + Vec3::new(-45., 80., 35.), focus, Vec3::Y);
        let frame = Frame {
            lights: v.lights,
            displacement: std::array::from_fn(|i| {
                let dp = self.centers[i] - v.centers[i];
                if mid && dp.length_squared() < 4. {
                    dp.extend(0.).to_array()
                } else {
                    [0.; 4]
                }
            }),
            clip: v.clip.to_cols_array_2d(),
            inverse: v.clip.inverse().to_cols_array_2d(),
            sun: sun.to_cols_array_2d(),
            previous: self.previous.unwrap_or(v.clip).to_cols_array_2d(),
            eye: v.eye.extend(v.time).to_array(),
            scene: [
                s.shadows as u8 as f32,
                v.autumn as u8 as f32,
                if v.preview { -0.0082 } else { 0.0082 },
                s.brightness,
            ],
            post: [
                width as f32,
                height as f32,
                s.aa as u8 as f32 + if self.cfg.format.is_srgb() { 2. } else { 0. },
                mid as u8 as f32,
            ],
        };
        self.q
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&frame));
        self.pending = mid;
        if render {
            self.index = 1 - self.index;
            self.previous = Some(v.clip);
            self.centers = v.centers;
            self.actors.upload(&self.d, &self.q, actors);
            self.q.write_texture(
                self.tracks.as_image_copy(),
                tracks,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(576 * 4),
                    rows_per_image: None,
                },
                self.tracks.size(),
            );
            self.triangles = (self.actors.count + self.scenery.count) / 3;
            let draw = |pass: &mut RenderPass| {
                self.scenery.draw(pass);
                self.actors.draw(pass);
            };
            if s.shadows {
                let mut pass = e.begin_render_pass(&RenderPassDescriptor {
                    label: Some("Sunlight"),
                    depth_stencil_attachment: Some(depth_attachment(&self.sun)),
                    ..Default::default()
                });
                pass.set_pipeline(&self.shadow);
                pass.set_bind_group(0, &self.global, &[]);
                draw(&mut pass);
            }
            let mut pass = e.begin_render_pass(&RenderPassDescriptor {
                label: Some("Arena"),
                color_attachments: &[Some(attachment(&self.targets.scene[self.index], false))],
                depth_stencil_attachment: Some(depth_attachment(&self.targets.depth)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.global, &[]);
            pass.set_pipeline(&self.main);
            pass.set_bind_group(1, &self.lighting, &[]);
            draw(&mut pass);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
        }
        render
    }
    #[allow(clippy::too_many_arguments)]
    pub fn present(
        &mut self,
        s: &Settings,
        view: Option<&View>,
        actors: &Mesh,
        tracks: &[u8],
        fg: bool,
        ctx: &egui::Context,
        out: egui::FullOutput,
        snap: Option<&str>,
    ) -> bool {
        let frame = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(SurfaceError::OutOfMemory) => panic!("Graphics memory exhausted"),
            Err(_) => {
                self.surface.configure(&self.d, &self.cfg);
                self.reset();
                return false;
            }
        };
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = self.d.create_command_encoder(&Default::default());
        let mut rendered = true;
        if let Some(v) = view {
            rendered = self.render_scene(&mut encoder, v, s, actors, tracks, fg);
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(attachment(&target, false))],
                ..Default::default()
            });
            pass.set_pipeline(&self.post);
            pass.set_bind_group(0, &self.targets.post[self.index], &[]);
            pass.draw(0..3, 0..1);
        } else {
            self.reset();
        }
        let (w, h) = (self.cfg.width, self.cfg.height);
        let screen = ScreenDescriptor {
            size_in_pixels: [w, h],
            pixels_per_point: out.pixels_per_point,
        };
        for (id, delta) in &out.textures_delta.set {
            self.gui.update_texture(&self.d, &self.q, *id, delta);
        }
        let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        let commands = self
            .gui
            .update_buffers(&self.d, &self.q, &mut encoder, &jobs, &screen);
        {
            let pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(attachment(&target, view.is_some()))],
                ..Default::default()
            });
            self.gui.render(&mut pass.forget_lifetime(), &jobs, &screen);
        }
        let pitch = (w * 4).next_multiple_of(256);
        let capture = snap
            .filter(|_| self.cfg.usage.contains(TextureUsages::COPY_SRC))
            .map(|path| {
                let b = self.d.create_buffer(&BufferDescriptor {
                    size: pitch as u64 * h as u64,
                    label: None,
                    mapped_at_creation: false,
                    usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                });
                encoder.copy_texture_to_buffer(
                    frame.texture.as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &b,
                        layout: TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(pitch),
                            rows_per_image: None,
                        },
                    },
                    frame.texture.size(),
                );
                (path, b)
            });
        self.q
            .submit(commands.into_iter().chain([encoder.finish()]));
        frame.present();
        for id in &out.textures_delta.free {
            self.gui.free_texture(id);
        }
        if let Some((path, b)) = capture {
            b.slice(..).map_async(MapMode::Read, |r| r.unwrap());
            let _ = self.d.poll(Maintain::Wait);
            let bytes = b.slice(..).get_mapped_range();
            let mut rgba: Vec<_> = bytes
                .chunks_exact(pitch as usize)
                .flat_map(|row| row[..w as usize * 4].iter().copied())
                .collect();
            for p in rgba.chunks_exact_mut(4) {
                if matches!(
                    self.cfg.format,
                    TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
                ) {
                    p.swap(0, 2);
                }
                p[3] = 255;
            }
            if let Err(e) = image::save_buffer(path, &rgba, w, h, image::ColorType::Rgba8) {
                eprintln!("{path}: {e}");
            }
        }
        rendered
    }
}
fn attachment(view: &TextureView, load: bool) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment {
        view,
        resolve_target: None,
        ops: Operations {
            load: if load {
                LoadOp::Load
            } else {
                LoadOp::Clear(Color::BLACK)
            },
            store: StoreOp::Store,
        },
    }
}
fn depth_attachment(view: &TextureView) -> RenderPassDepthStencilAttachment<'_> {
    RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations {
            load: LoadOp::Clear(1.),
            store: StoreOp::Store,
        }),
        stencil_ops: None,
    }
}
