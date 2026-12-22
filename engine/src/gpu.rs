use crate::chart::DecorationDef;
use crate::engine::{GameEngine, VfxUniforms, NUM_ROOMS};
use crate::text::{TextRasterizer, TEXT_H, TEXT_W};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use wgpu::util::DeviceExt;

pub const ROOM_W: u32 = 704; // 2x of Rhythm Doctor native 352
pub const ROOM_H: u32 = 396; // 2x of Rhythm Doctor native 198
const BASE_W_F: f32 = 352.0;
const BASE_H_F: f32 = 198.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct SpriteUniform {
    rect: [f32; 4],
    params: [f32; 4],
    cam: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CompositeUniform {
    cam: [f32; 4],
    flags: [f32; 4],
}

struct RoomTargets {
    tex_a: wgpu::Texture,
    view_a: wgpu::TextureView,
    view_b: wgpu::TextureView,
    tex_c: wgpu::Texture,
    view_c: wgpu::TextureView,
    read_buf: wgpu::Buffer,
    bg_flash_buf: wgpu::Buffer,
    bg_flash_bg: wgpu::BindGroup,
    fg_flash_buf: wgpu::Buffer,
    fg_flash_bg: wgpu::BindGroup,
    text_tex: wgpu::Texture,
    _text_buf: wgpu::Buffer,
    text_bg: wgpu::BindGroup,
    last_text_sig: u64,
    static_readback: bool,
    backdrop_key: (usize, i64),
    last_has_text: bool,
    vfx_buf: wgpu::Buffer,
    vfx_bg_a: wgpu::BindGroup,
    vfx_bg_b: wgpu::BindGroup,
}

struct DecGpu {
    w: f32,
    h: f32,
    buf: wgpu::Buffer,
    bg: wgpu::BindGroup,
}

pub struct WindowGpu {
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    comp_buf: wgpu::Buffer,
    comp_bgs: Vec<wgpu::BindGroup>, // indexed by room 0..NUM_ROOMS
    pub last_size: (u32, u32),
    pub last_config_at: std::time::Instant,
    pub real_alpha: bool,
    pub layered: bool,
}

pub struct GpuRenderer {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface_format: wgpu::TextureFormat,
    sprite_bgl: wgpu::BindGroupLayout,
    sprite_pipe: wgpu::RenderPipeline,
    vfx_geom_pipe: wgpu::RenderPipeline,
    vfx_post_pipe: wgpu::RenderPipeline,
    glitch_pipe: wgpu::RenderPipeline,
    comp_bgl: wgpu::BindGroupLayout,
    comp_pipe: wgpu::RenderPipeline,
    nearest_samp: wgpu::Sampler,
    linear_samp: wgpu::Sampler,
    rooms: Vec<RoomTargets>,
    pub room_revision: [u64; NUM_ROOMS],
    decs: Vec<DecGpu>,
    text_raster: TextRasterizer,
}

impl GpuRenderer {
    pub fn new(
        instance: wgpu::Instance,
        first_surface: &wgpu::Surface<'static>,
        decorations: &[DecorationDef],
        images: &HashMap<String, (u32, u32, Vec<u8>)>,
    ) -> Result<Self, String> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(first_surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("request adapter: {e}"))?;

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("WindowDance Device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            default_queue: Default::default(),
            experimental_features: wgpu::ExperimentalFeatures::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("request device: {e}"))?;

        let caps = first_surface.get_capabilities(&adapter);
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                !matches!(
                    f,
                    wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
                )
            })
            .unwrap_or(caps.formats[0]);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("WindowDance Shaders"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders.wgsl").into()),
        });

        let nearest_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Nearest Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let linear_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Linear Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let common_bgl = |label: &str| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            })
        };

        let sprite_bgl = common_bgl("Sprite BGL");
        let vfx_bgl = common_bgl("VFX BGL");
        let comp_bgl = common_bgl("Composite BGL");

        let make_layout = |bgl: &wgpu::BindGroupLayout, label: &str| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[Some(bgl)],
                immediate_size: 0,
            })
        };

        let sprite_pl = make_layout(&sprite_bgl, "Sprite PL");
        let vfx_pl = make_layout(&vfx_bgl, "VFX PL");
        let comp_pl = make_layout(&comp_bgl, "Composite PL");

        let sprite_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Sprite Pipeline"),
            layout: Some(&sprite_pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_sprite"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_sprite"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let make_full_pipe = |pl: &wgpu::PipelineLayout,
                              fs_entry: &str,
                              format: wgpu::TextureFormat,
                              label: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(pl),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_full"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs_entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };

        let vfx_geom_pipe = make_full_pipe(
            &vfx_pl,
            "fs_vfx_geom",
            wgpu::TextureFormat::Rgba8Unorm,
            "VFX Geom Pipeline",
        );
        let vfx_post_pipe = make_full_pipe(
            &vfx_pl,
            "fs_vfx_post",
            wgpu::TextureFormat::Rgba8Unorm,
            "VFX Post Pipeline",
        );
        let glitch_pipe = make_full_pipe(
            &vfx_pl,
            "fs_glitch",
            wgpu::TextureFormat::Rgba8Unorm,
            "Glitch Pipeline",
        );
        let comp_pipe = make_full_pipe(
            &comp_pl,
            "fs_composite",
            surface_format,
            "Composite Pipeline",
        );

        // White 1x1 texture for solid flash quads.
        let white_tex = upload_rgba(&device, &queue, "White", 1, 1, &[255, 255, 255, 255]);
        let white_view = white_tex.create_view(&wgpu::TextureViewDescriptor::default());

        // Upload each unique decoration PNG once.
        let mut tex_views: HashMap<String, (u32, u32, wgpu::TextureView)> = HashMap::new();
        for (name, (w, h, rgba)) in images {
            let tex = upload_rgba(&device, &queue, name, *w, *h, rgba);
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            tex_views.insert(name.clone(), (*w, *h, view));
        }

        // Pre-build per-decoration uniform buffer + bind group.
        let zero_spr = SpriteUniform {
            rect: [0.0; 4],
            params: [0.0, 1.0, 0.0, 0.0],
            cam: [50.0, 50.0, BASE_W_F, BASE_H_F],
            color: [1.0; 4],
        };
        let mut decs = Vec::with_capacity(decorations.len());
        for def in decorations {
            let (tw, th, view) = tex_views
                .get(&def.filename)
                .map(|(w, h, v)| (*w as f32, *h as f32, v))
                .unwrap_or((1.0, 1.0, &white_view));
            let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Dec Uniform"),
                contents: bytemuck::bytes_of(&zero_spr),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Dec BG"),
                layout: &sprite_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&nearest_samp),
                    },
                ],
            });
            decs.push(DecGpu {
                w: tw,
                h: th,
                buf,
                bg,
            });
        }

        // Pre-allocate 5 room offscreen render-target triplets (A = base, B = geom, C = post).
        let zero_vfx = VfxUniforms {
            time_and_beat: [0.0; 4],
            p0: [0.0; 4],
            p1: [0.0; 4],
            p2: [0.0, 0.0, 0.0, 1.0],
            p3: [1.0, 0.0, 0.0, 0.0],
            p4: [0.0; 4],
            p5: [1.0, 0.0, 0.5, 0.5],
            p6: [0.0, 0.3, 0.0, 0.0],
            p7: [0.0; 4],
            p8: [0.0; 4],
            p9: [0.0; 4],
            p10: [0.0, 0.0, -1.0, 0.0],
            p11: [0.0; 4],
            bloom_color: [1.0; 4],
            embers_color: [1.0; 4],
            diamonds_color: [1.0; 4],
            eyes_color: [1.0; 4],
            backdrop_fx: [0.0; 4],
        };
        let mut rooms = Vec::with_capacity(NUM_ROOMS);
        for ri in 0..NUM_ROOMS {
            let make_rt = |tag: &str, extra_usage: wgpu::TextureUsages| {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(&format!("Room{ri}_{tag}")),
                    size: wgpu::Extent3d {
                        width: ROOM_W,
                        height: ROOM_H,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING
                        | extra_usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
                (tex, view)
            };
            let (tex_a, view_a) = make_rt("A", wgpu::TextureUsages::COPY_SRC);
            let (_, view_b) = make_rt("B", wgpu::TextureUsages::empty());
            let (tex_c, view_c) = make_rt("C", wgpu::TextureUsages::COPY_SRC);
            // ROOM_W = 704 -> 704 * 4 = 2816 bytes/row (exact multiple of 256).
            let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("Room{ri}_ReadBuf")),
                size: (ROOM_W * ROOM_H * 4) as u64,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            let mk_flash = || {
                let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Flash UBuf"),
                    contents: bytemuck::bytes_of(&zero_spr),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Flash BG"),
                    layout: &sprite_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: buf.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&white_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&nearest_samp),
                        },
                    ],
                });
                (buf, bg)
            };
            let (bg_flash_buf, bg_flash_bg) = mk_flash();
            let (fg_flash_buf, fg_flash_bg) = mk_flash();

            let text_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&format!("Room{ri}_Text")),
                size: wgpu::Extent3d {
                    width: TEXT_W,
                    height: TEXT_H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let text_view = text_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let text_uni = SpriteUniform {
                rect: [BASE_W_F * 0.5, BASE_H_F * 0.5, BASE_W_F, BASE_H_F],
                params: [0.0, 1.0, 0.0, 2.0], // >=1.5 skips room camera transform
                cam: [50.0, 50.0, BASE_W_F, BASE_H_F],
                color: [1.0; 4],
            };
            let text_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Text UBuf"),
                contents: bytemuck::bytes_of(&text_uni),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let text_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Text BG"),
                layout: &sprite_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: text_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&text_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&linear_samp),
                    },
                ],
            });

            let vfx_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("VFX UBuf"),
                contents: bytemuck::bytes_of(&zero_vfx),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let mk_vfx_bg = |view: &wgpu::TextureView, tag: &str| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(tag),
                    layout: &vfx_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: vfx_buf.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&linear_samp),
                        },
                    ],
                })
            };
            let vfx_bg_a = mk_vfx_bg(&view_a, "VFX BG A");
            let vfx_bg_b = mk_vfx_bg(&view_b, "VFX BG B");

            rooms.push(RoomTargets {
                tex_a,
                view_a,
                view_b,
                tex_c,
                view_c,
                read_buf,
                bg_flash_buf,
                bg_flash_bg,
                fg_flash_buf,
                fg_flash_bg,
                text_tex,
                _text_buf: text_buf,
                text_bg,
                last_text_sig: u64::MAX,
                static_readback: false,
                backdrop_key: (0, 0),
                last_has_text: false,
                vfx_buf,
                vfx_bg_a,
                vfx_bg_b,
            });
        }

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
            surface_format,
            sprite_bgl,
            sprite_pipe,
            vfx_geom_pipe,
            vfx_post_pipe,
            glitch_pipe,
            comp_bgl,
            comp_pipe,
            nearest_samp,
            linear_samp,
            rooms,
            room_revision: [0; NUM_ROOMS],
            decs,
            text_raster: TextRasterizer::new(),
        })
    }

    pub fn backend_info(&self) -> String {
        let info = self.adapter.get_info();
        format!("{} ({:?})", info.name, info.backend)
    }

    pub fn create_window_gpu(&self, surface: wgpu::Surface<'static>, w: u32, h: u32) -> WindowGpu {
        let caps = surface.get_capabilities(&self.adapter);
        let present_mode = [
            wgpu::PresentMode::Immediate,
            wgpu::PresentMode::Mailbox,
            wgpu::PresentMode::AutoNoVsync,
            wgpu::PresentMode::Fifo,
        ]
        .into_iter()
        .find(|m| caps.present_modes.contains(m))
        .unwrap_or(wgpu::PresentMode::Fifo);

        let alpha_mode = [
            wgpu::CompositeAlphaMode::PreMultiplied,
            wgpu::CompositeAlphaMode::PostMultiplied,
            wgpu::CompositeAlphaMode::Auto,
        ]
        .into_iter()
        .find(|m| caps.alpha_modes.contains(m))
        .unwrap_or(caps.alpha_modes[0]);
        let real_alpha = matches!(
            alpha_mode,
            wgpu::CompositeAlphaMode::PreMultiplied | wgpu::CompositeAlphaMode::PostMultiplied
        );

        let w = w.max(1);
        let h = h.max(1);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: self.surface_format,
            color_space: wgpu::SurfaceColorSpace::default(),
            width: w,
            height: h,
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        // Keep one presentation path per HWND throughout the show.
        let layered = true;
        if !layered {
            surface.configure(&self.device, &config);
        }

        let comp_uni = CompositeUniform {
            cam: [0.0, 0.0, 1.0, 0.0],
            flags: [0.0; 4],
        };
        let comp_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Comp UBuf"),
                contents: bytemuck::bytes_of(&comp_uni),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
        let comp_bgs = self
            .rooms
            .iter()
            .map(|r| {
                self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Comp BG"),
                    layout: &self.comp_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: comp_buf.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&r.view_c),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.nearest_samp),
                        },
                    ],
                })
            })
            .collect();

        WindowGpu {
            surface,
            config,
            comp_buf,
            comp_bgs,
            last_size: (w, h),
            last_config_at: std::time::Instant::now(),
            real_alpha,
            layered,
        }
    }

    pub fn render_frame(
        &mut self,
        engine: &GameEngine,
        fx: usize,
        bands: [f32;3],
        tech: &crate::tech::Track,
        win_gpus: &mut [WindowGpu],
        layered_out: &mut [Option<Vec<u8>>; NUM_ROOMS],
    ) {
        let now = engine.now_sec;

        // Only render rooms referenced by at least one visible window.
        let mut need_room = [false; NUM_ROOMS];
        let mut need_readback = [false; NUM_ROOMS];
        for (i, w) in engine.windows.iter().enumerate() {
            if w.should_present() {
                let ri = (w.room_index.clamp(0, (NUM_ROOMS - 1) as i32)) as usize;
                need_room[ri] = true;
                if win_gpus[i].layered || (w.is_transparent() && !win_gpus[i].real_alpha) {
                    need_readback[ri] = true;
                }
            }
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Frame Encoder"),
            });

        // --- Stage 1: render each active room (base -> VFX geom -> VFX post) ---
        for ri in 0..NUM_ROOMS {
            if !need_room[ri] {
                continue;
            }
            let rstate = &engine.rooms[ri];
            let cam_a = rstate.camera.angle.get(now) as f32;

            let bg_col = rstate.bg_flash.rgba(now);
            let fg_col = rstate.fg_flash.rgba(now);

            // Compute text signature for this room so ab_glyph only rasterizes when text changes.
            let mut hasher = DefaultHasher::new();
            let mut count = 0usize;
            let mut step_at = 0.0f64;
            for t in engine.room_texts(ri) {
                let a_q = (t.alpha(now) * 100.0).round() as u32;
                if a_q > 0 {
                    step_at = step_at.max(t.step_at);
                    t.id.hash(&mut hasher);
                    t.created_at.to_bits().hash(&mut hasher);
                    t.current_step.hash(&mut hasher);
                    a_q.hash(&mut hasher);
                    count += 1;
                }
            }
            // The intro warning remains readable even with the lyric layer off.
            let timed = engine.chart.jizura_lyrics && count > 0 && now >= 4.0;
            let lyrics = timed && !tech.hide_lyrics;
            let native = tech.native.as_ref().filter(|_| !timed && !tech.hide_lyrics).and_then(|d|
                d.at(now, ri).map(|(i,c)| (d,i,c))
            );
            let frame = if tech.hide_lyrics { None } else { tech.index(now, ri) };
            // A wipe may remain marked visible long after leaving the room.
            // Cull before deciding whether the cached room is reusable.
            let mut active_decs = Vec::new();
            if !tech.hide_deco {
                for (di, dec) in engine.decorations.iter().enumerate() {
                    if !dec.visible || !dec.def.rooms.contains(&ri) { continue; }
                    let dg = &self.decs[di];
                    if let Some(f) = crate::deco::frame(dec, [dg.w, dg.h], now, engine.crotchet) {
                        active_decs.push((di, f));
                    }
                }
            }
            let has_deco = !active_decs.is_empty();
            let sig = if tech.hide_text_at(engine.chart.jizura_lyrics, now) { 0 }
                else if let Some((_,i,_)) = native { (1u64 << 62) + 2 * i as u64 } else if let Some(i) = frame { 2 * (i as u64 + 1) } else if count == 0 { 0 } else { hasher.finish() | 1 };
            let prev_sig = self.rooms[ri].last_text_sig;
            // Geometry/color filters cannot create covered pixels on an empty
            // room. Keep the shader effects that generate their own alpha.
            let empty = sig == 0 && !has_deco
                && bg_col[3] <= 0.002 && fg_col[3] <= 0.002;
            // Only the dedicated full-screen layer may receive procedural art.
            let ambient = if fx != 0 && engine.backdrop && engine.windows[0].room_index == ri as i32
                && !engine.windows[1..].iter().any(|w| w.should_present() && w.room_index == ri as i32)
            { fx } else { 0 };
            let key = if ambient == 0 { (0, 0) } else { (ambient, (now * 30.0).floor() as i64) };
            let pulse = !empty && (bands[0] > 0.005 || bands[2] > 0.005);
            let plain = !pulse && win_gpus.iter().all(|g| g.layered)
                && (!rstate.vfx.has_active_effect(now)
                    || (empty && !rstate.vfx.generates_pixels(now)));
            // A moving viewport can reuse an unchanged room. Never reuse postprocessed
            // frames, even if the text itself is still the same.
            let direct = plain && ambient == 0;
            let reusable = native.is_none() && !lyrics && plain && !has_deco
                && bg_col[3] <= 0.002 && fg_col[3] <= 0.002;
            if reusable && self.rooms[ri].backdrop_key == key && self.rooms[ri].static_readback && sig == prev_sig
                && layered_out[ri].as_ref().is_some_and(|pixels| !pixels.is_empty())
            {
                need_readback[ri] = false;
                continue;
            }
            self.rooms[ri].backdrop_key = key;
            self.rooms[ri].static_readback = reusable;
            let prev_has = self.rooms[ri].last_has_text;
            let has_text = if sig == prev_sig {
                prev_has
            } else if let Some((d,_,cue)) = native {
                self.text_raster.native_mask(&cue.text, d.wide)
            } else if sig == 0 {
                false
            } else if lyrics {
                self.text_raster.lyric_mask(engine.room_texts(ri), now) > 0
            } else if let Some(i) = frame {
                tech.render(i, &mut self.text_raster.buffer) || self.text_raster.draw_room_texts(engine.room_texts(ri), now)
            } else {
                self.text_raster.draw_room_texts(engine.room_texts(ri), now)
            };
            self.rooms[ri].last_text_sig = sig;
            self.rooms[ri].last_has_text = has_text;
            let rt = &self.rooms[ri];

            self.queue.write_buffer(
                &rt.bg_flash_buf,
                0,
                bytemuck::bytes_of(&SpriteUniform {
                    rect: [BASE_W_F * 0.5, BASE_H_F * 0.5, BASE_W_F, BASE_H_F],
                    params: [0.0, 1.0, 0.0, 1.0],
                    cam: [50.0, 50.0, BASE_W_F, BASE_H_F],
                    color: bg_col,
                }),
            );
            self.queue.write_buffer(
                &rt.fg_flash_buf,
                0,
                bytemuck::bytes_of(&SpriteUniform {
                    rect: [BASE_W_F * 0.5, BASE_H_F * 0.5, BASE_W_F, BASE_H_F],
                    params: [0.0, 1.0, 0.0, 1.0],
                    cam: [50.0, 50.0, BASE_W_F, BASE_H_F],
                    color: fg_col,
                }),
            );

            if has_text && (lyrics || native.is_some() || sig != prev_sig) {
                let mut u = SpriteUniform {
                    rect: [BASE_W_F*0.5, BASE_H_F*0.5, BASE_W_F, BASE_H_F],
                    params: [0.,1.,0.,2.], cam: [50.,50.,BASE_W_F,BASE_H_F], color: [1.;4],
                };
                if lyrics {
                    let beat = ((now-engine.chart.offset_sec)/engine.crotchet) as f32;
                    let age = ((now-step_at)/engine.crotchet).clamp(0.,1.) as f32;
                    u.params = [0.,age,beat,19.]; // native_text kind 16
                    u.cam[0] = 2.;
                    u.cam[1] = 1.;
                    u.color = [0.,0.835,1.,0.75];
                    if let Some(d) = &tech.native {
                        u.cam[0] = d.chroma;
                        u.cam[1] = d.motion;
                        u.color = [d.accent[0],d.accent[1],d.accent[2],d.bloom];
                    }
                } else if let Some((d,_,cue)) = native {
                    let p = ((now-cue.start)/(cue.end-cue.start)) as f32;
                    let beat = ((now-engine.chart.offset_sec)/engine.crotchet) as f32;
                    let kick = if d.impact { bands[0]*0.09 } else { 0. };
                    u.rect[2] *= 1. + kick;
                    u.rect[3] *= 1. + kick;
                    u.params = [0., p, beat, 3. + cue.effect as f32];
                    u.cam[0] = d.chroma;
                    u.cam[1] = d.motion;
                    u.color = [d.accent[0],d.accent[1],d.accent[2],d.bloom];
                }
                self.queue.write_buffer(&rt._text_buf,0,bytemuck::bytes_of(&u));
            }
            if sig != prev_sig && has_text {
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &rt.text_tex,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &self.text_raster.buffer,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(TEXT_W * 4),
                        rows_per_image: Some(TEXT_H),
                    },
                    wgpu::Extent3d {
                        width: TEXT_W,
                        height: TEXT_H,
                        depth_or_array_layers: 1,
                    },
                );
            }

            // Upload decoration uniforms for sprites visible in this room.
            for &(di, ref f) in &active_decs {
                let dg = &self.decs[di];
                let dec = &engine.decorations[di];
                let mirror = matches!(dec.def.asset_class,
                    crate::chart::AssetClass::CloudNear | crate::chart::AssetClass::CloudFar);
                // Dark masks need replacement RGB, not multiplication by black.
                let mask = dec.def.tint.is_some() && matches!(dec.def.asset_class,
                    crate::chart::AssetClass::Grain | crate::chart::AssetClass::Haze);
                // Presentation already applies camera position and zoom. Only
                // rotation belongs here, around the center of the room.
                let (sin, cos) = cam_a.sin_cos();
                let mut rect = f.rect;
                let dx = rect[0] - BASE_W_F * 0.5;
                let dy = rect[1] - BASE_H_F * 0.5;
                rect[0] = BASE_W_F * 0.5 + dx * cos + dy * sin;
                rect[1] = BASE_H_F * 0.5 - dx * sin + dy * cos;
                self.queue.write_buffer(
                    &dg.buf, 0, bytemuck::bytes_of(&SpriteUniform {
                        rect,
                        params: [f.angle + cam_a, f.repeat[0], f.repeat[1], if mask { -3.0 } else if mirror { -2.0 } else { -1.0 }],
                        cam: [f.scroll[0], f.scroll[1], BASE_W_F, BASE_H_F],
                        color: f.color,
                    }),
                );
            }

            // Draw base scene into view_a (clear alpha = 0 for transparent windows).
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Room Base Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &rt.view_a,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&self.sprite_pipe);

                if bg_col[3] > 0.002 {
                    pass.set_bind_group(0, &rt.bg_flash_bg, &[]);
                    pass.draw(0..6, 0..1);
                }
                for (di, _) in active_decs {
                    pass.set_bind_group(0, &self.decs[di].bg, &[]);
                    pass.draw(0..6, 0..1);
                }
                if has_text {
                    pass.set_bind_group(0, &rt.text_bg, &[]);
                    pass.draw(0..6, 0..1);
                }
                if fg_col[3] > 0.002 {
                    pass.set_bind_group(0, &rt.fg_flash_bg, &[]);
                    pass.draw(0..6, 0..1);
                }
            }

            // VFX uniform upload & two-pass GPU post-processing (A -> B -> C).

            if !direct {
                let mut uni = rstate.vfx.pack_uniforms(now, engine.crotchet);
                uni.backdrop_fx[0] = ambient as f32;
                if tech.hide_deco { uni.backdrop_fx[3] = 0.0; }
                if pulse {
                    uni.p6[0] = uni.p6[0].max(12. * bands[0]);
                    if uni.p0[0].abs() < 36. * bands[2] { uni.p0[0] = 36. * bands[2]; }
                }
                self.queue
                    .write_buffer(&rt.vfx_buf, 0, bytemuck::bytes_of(&uni));

                let mut draw = |label, view, pipeline, inputs: &wgpu::BindGroup| {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some(label),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            resolve_target: None,
                            depth_slice: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_pipeline(pipeline);
                    pass.set_bind_group(0, inputs, &[]);
                    pass.draw(0..3, 0..1);
                };
                if plain {
                    // No chart filters. Sample the base directly in the ambient pass.
                    draw("Backdrop FX", &rt.view_c, &self.vfx_post_pipe, &rt.vfx_bg_a);
                } else {
                    draw("VFX Geom Pass", &rt.view_b, &self.vfx_geom_pipe, &rt.vfx_bg_a);
                    if rstate.vfx.glitch_obstruction.get(now) > 0.01 {
                        // A is free after geometry. Reuse it for the uncorrupted post pass.
                        draw("VFX Post Pass", &rt.view_a, &self.vfx_post_pipe, &rt.vfx_bg_b);
                        draw("Glitch Pass", &rt.view_c, &self.glitch_pipe, &rt.vfx_bg_a);
                    } else {
                        draw("VFX Post Pass", &rt.view_c, &self.vfx_post_pipe, &rt.vfx_bg_b);
                    }
                }
            }
            if need_readback[ri] {
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo {
                        texture: if direct { &rt.tex_a } else { &rt.tex_c },
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::TexelCopyBufferInfo {
                        buffer: &rt.read_buf,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(ROOM_W * 4),
                            rows_per_image: Some(ROOM_H),
                        },
                    },
                    wgpu::Extent3d {
                        width: ROOM_W,
                        height: ROOM_H,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }

        // --- Stage 2: composite opaque windows onto their OS swapchain ---
        let mut to_present = Vec::new();

        for (i, w) in engine.windows.iter().enumerate() {
            if !w.should_present() {
                continue;
            }
            let wg = &mut win_gpus[i];
            if wg.layered || (w.is_transparent() && !wg.real_alpha) {
                // Presented via Win32 UpdateLayeredWindow with real 8-bit per-pixel alpha!
                continue;
            }
            let tex = match wg.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t)
                | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    let nw = w.view_size[0].round().max(1.0) as u32;
                    let nh = w.view_size[1].round().max(1.0) as u32;
                    wg.config.width = nw;
                    wg.config.height = nh;
                    wg.surface.configure(&self.device, &wg.config);
                    wg.last_size = (nw, nh);
                    wg.last_config_at = std::time::Instant::now();
                    continue;
                }
                _ => continue,
            };
            let view = tex
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            let ri = (w.room_index.clamp(0, (NUM_ROOMS - 1) as i32)) as usize;

            let cu = CompositeUniform {
                cam: [
                    w.cam_pos_x.get(now) as f32,
                    w.cam_pos_y.get(now) as f32,
                    w.viewport_zoom(now) as f32,
                    w.cam_angle.get(now) as f32,
                ],
                flags: [
                    if w.is_transparent() { 1.0 } else { 0.0 },
                    0.0,
                    if wg.real_alpha { 1.0 } else { 0.0 },
                    0.0,
                ],
            };
            self.queue
                .write_buffer(&wg.comp_buf, 0, bytemuck::bytes_of(&cu));

            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Window Composite Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(if w.is_transparent() {
                                if wg.real_alpha {
                                    wgpu::Color::TRANSPARENT
                                } else {
                                    wgpu::Color {
                                        r: 1.0 / 255.0,
                                        g: 2.0 / 255.0,
                                        b: 3.0 / 255.0,
                                        a: 1.0,
                                    }
                                }
                            } else {
                                wgpu::Color::BLACK
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&self.comp_pipe);
                pass.set_bind_group(0, &wg.comp_bgs[ri], &[]);
                pass.draw(0..3, 0..1);
            }
            to_present.push(tex);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        for tex in to_present {
            self.queue.present(tex);
        }

        // --- Stage 3: read back transparent room RGBA buffers for UpdateLayeredWindow ---
        // Enqueue all active rooms before waiting on the GPU once.
        let mut pending = Vec::new();
        for ri in 0..NUM_ROOMS {
            if !need_readback[ri] {
                continue;
            }
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            self.rooms[ri]
                .read_buf
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    let _ = tx.send(result);
                });
            pending.push((ri, rx));
        }
        if !pending.is_empty() {
            let poll = self.device.poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(2)),
            });
            for (ri, rx) in pending {
                let slice = self.rooms[ri].read_buf.slice(..);
                if let Some(pixels) = layered_out[ri].as_mut() {
                    pixels.clear();
                }
                if matches!(rx.try_recv(), Ok(Ok(()))) {
                    if let Ok(data) = slice.get_mapped_range() {
                        self.room_revision[ri] += 1;
                        let slot = layered_out[ri]
                            .get_or_insert_with(|| vec![0u8; (ROOM_W * ROOM_H * 4) as usize]);
                        if slot.len() != data.len() {
                            slot.resize(data.len(), 0);
                        }
                        // Room targets already store premultiplied RGB from ALPHA_BLENDING.
                        // Swizzle RGBA -> BGRA without double-premultiplying, and defer clamping until presentation
                        // because Win32 UpdateLayeredWindow (AC_SRC_ALPHA) corrupts pixels with RGB > A.
                        for (src, dst) in data.chunks_exact(4).zip(slot.chunks_exact_mut(4)) {
                            let a = src[3];
                            dst[0] = src[2].min(a);
                            dst[1] = src[1].min(a);
                            dst[2] = src[0].min(a);
                            dst[3] = a;
                        }
                    }
                    self.rooms[ri].read_buf.unmap();
                } else if poll.is_err() {
                    self.rooms[ri].read_buf.unmap();
                }
            }
        }
    }
}

fn upload_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    w: u32,
    h: u32,
    rgba: &[u8],
) -> wgpu::Texture {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w.max(1) * 4),
            rows_per_image: Some(h.max(1)),
        },
        wgpu::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
    );
    tex
}

#[allow(dead_code)]
fn _keep_unused_fields(_: &RoomTargets) {}
