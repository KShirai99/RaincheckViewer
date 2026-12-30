//! Focus-aware Exact transparency. The opaque lens result remains separate
//! until the defocused foreground and background have their own coverage.
use crate::pipeline_cache::CachedPipelines;
use wgpu::util::DeviceExt;

// Four colours in the same RGB9E5 encoding as the exact slots, plus
// coverage and radius as half floats. The two targets stay within 32 B/px.
const PLANE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Uint;
const MIX: &str = include_str!("shaders/alpha_lens.wgsl");
pub(crate) fn source() -> String {
    let mut code = crate::blend_exact::order_source().replace("@group(3)", "@group(0)");
    // Specialize only the three places where the production resolver admits
    // a fragment. Previews and the normal non-lens pipelines pay no cost.
    for (from, to) in [
        ("key == 0u || place < under", "key == 0u || place < under || !keep_place(place)"),
        (
            "let code = (word & 7u) - 1u;",
            "if (!keep_place(word >> 8u)) { continue; } let code = (word & 7u) - 1u;",
        ),
        (
            "let range = textureLoad(blend_range, vec2<i32>(clip.xy), 0);",
            "var range = textureLoad(blend_range, vec2<i32>(clip.xy), 0);
          if (range.w > 0.0 && !keep_place(u32((range.x+1.0)*f32(1u<<blend_order.shift)-1.0))) { range=vec4f(0); }",
        ),
    ] {
        debug_assert_eq!(code.matches(from).count(), 1, "{from}");
        code = code.replace(from, to);
    }
    [
        code.as_str(),
        include_str!("shaders/iris.wgsl"),
        include_str!("shaders/alpha_planes.wgsl"),
    ]
    .join("\n")
}

pub(crate) struct Lens {
    split: wgpu::RenderPipeline,
    merge: wgpu::RenderPipeline,
    params: wgpu::BindGroupLayout,
    layers: wgpu::BindGroupLayout,
    images: Option<((u32, u32), [wgpu::TextureView; 2])>,
}

impl Lens {
    pub fn new(device: &wgpu::Device, hdr: wgpu::TextureFormat) -> Self {
        let [_, read] = crate::blend_exact::layouts(device);
        let params = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("alpha focus"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let entries = [
            crate::dof::tex(0, wgpu::TextureSampleType::Uint),
            crate::dof::tex(1, wgpu::TextureSampleType::Uint),
            crate::dof::tex(2, wgpu::TextureSampleType::Float { filterable: false }),
        ];
        let layers = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("alpha layers"),
            entries: &entries,
        });
        let make = |code: String, group: &wgpu::BindGroupLayout, name: &str, format, n: usize| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(code.into()),
            });
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: &[Some(group), Some(&params)],
                immediate_size: 0,
            });
            let targets = vec![
                Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL
                });
                n
            ];
            device.create_render_pipeline_cached(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(name),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            split: make(source(), &read, "split", PLANE_FORMAT, 2),
            merge: make(MIX.to_owned(), &layers, "composite", hdr, 1),
            params,
            layers,
            images: None,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        order: &wgpu::BindGroup,
        opaque: &wgpu::TextureView,
        out: &wgpu::TextureView,
        proj: glam::Mat4,
        lens: &crate::DepthOfField,
        size: (u32, u32),
    ) {
        if self.images.as_ref().is_none_or(|(s, _)| *s != size) {
            let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
            self.images = Some((
                size,
                std::array::from_fn(|_| crate::renderer::make_view(device, "alpha plane", size.0, size.1, PLANE_FORMAT, 1, usage).1),
            ));
        }
        let images = &self.images.as_ref().expect("allocated above").1;
        let mut data = [[0.0; 4]; 5];
        data[..4].copy_from_slice(&proj.inverse().to_cols_array_2d());
        data[4] = [lens.coc_scale, lens.focus, lens.focus_far, lens.max_coc.clamp(1.0, 128.0)];
        let config = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("alpha lens"),
            contents: bytemuck::cast_slice(&data),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let params = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("alpha lens"),
            layout: &self.params,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: config.as_entire_binding(),
            }],
        });
        let entries: [_; 3] = std::array::from_fn(|i| wgpu::BindGroupEntry {
            binding: i as u32,
            resource: wgpu::BindingResource::TextureView(images.get(i).unwrap_or(opaque)),
        });
        let layers = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("alpha lens"),
            layout: &self.layers,
            entries: &entries,
        });
        for (pipe, bg, targets) in [
            (&self.split, order, images.as_slice()),
            (&self.merge, &layers, std::slice::from_ref(out)),
        ] {
            let attachments: Vec<_> = targets
                .iter()
                .map(|view| {
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                })
                .collect();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alpha lens"),
                color_attachments: &attachments,
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, bg, &[]);
            pass.set_bind_group(1, &params, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
#[test]
fn isolated_lens_uses_depth_of_sorted_fragments_and_haze() {
    for code in [source().as_str(), MIX] {
        let module = naga::front::wgsl::parse_str(code).unwrap_or_else(|e| panic!("{}", e.emit_to_string(code)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(code)));
    }
}
