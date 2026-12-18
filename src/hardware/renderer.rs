use std::sync::{Arc, Mutex};

use wgpu::{BindGroup, Buffer, CurrentSurfaceTexture};
use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop, window::{Window, WindowAttributes}};

use crate::hardware::{Peripheral, lcd::{self, FONT_1, LCD_ASPECT_RATIO, LCD_HEIGHT, LCD_WIDTH, LCDFrame}};

type Peripherals = Vec<Arc<Mutex<Box<dyn Peripheral>>>>;

pub struct App {
    renderer: Option<DisplayRenderer>,
    window: Option<Arc<Window>>,
    peripherals: Peripherals,
}

impl App {
    pub fn new(peripherals: Peripherals) -> Self {
        Self { renderer: None, window: None, peripherals }
    }

    pub fn get_peripherals(&mut self) -> &mut Peripherals {
        &mut self.peripherals
    }
}

fn collect_frames(peripherals: &Peripherals) -> Vec<LCDFrame> {
        let mut frames = Vec::new();
        for peripheral in peripherals {
            let Ok(mut peripheral) = peripheral.lock() else {
                eprintln!("Skipping a poisoned peripheral mutex");
                continue;
            };

            if let Some(lcd) = peripheral.try_downcast_as_lcd() {
                frames.push(lcd.frame());
            }
        }
        frames
    }

fn aspect_viewport(
    window_width: u32,
    window_height: u32,
    aspect: f32,
) -> (f32, f32, f32, f32) {
    let window_aspect = window_width as f32 / window_height as f32;

    if window_aspect > aspect {
        let width = window_height as f32 * aspect;
        ((window_width as f32 - width) / 2.0, 0.0, width, window_height as f32)
    } else {
        let height = window_width as f32 / aspect;
        (0.0, (window_height as f32 - height) / 2.0, window_width as f32, height)
    }
}


impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default()
                    .with_title("LCD emulator")
                    .with_inner_size(winit::dpi::PhysicalSize::new(
                        LCD_WIDTH as u32,
                        LCD_HEIGHT as u32,
                    )))
                .expect("create window"),
        );

        let renderer = pollster::block_on(DisplayRenderer::new(window.clone()))
            .expect("create display renderer");

        self.window = Some(window);
        self.renderer = Some(renderer);
    }

    // Add window_event(...) here to handle close, resize, and redraw events.
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    )
    {
        // Ignore events for any window this app isn't managing.
        let Some(window) = &self.window else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }

            WindowEvent::RedrawRequested => {
                let frames = collect_frames(&self.peripherals);

                if let Some(renderer) = &mut self.renderer {
                    renderer.render(&frames);
                }
            }

            _ => {}
        }
    }
}

pub struct DisplayRenderer {
    // Keep the window alive for as long as the surface uses it.
    window: Arc<Window>,

    // The surface is what wgpu draws into for this window.
    surface: wgpu::Surface<'static>,

    // GPU objects used to draw.
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,

    // You’ll create these as you add the shader and LCD data.
    pipeline: wgpu::RenderPipeline,
    text_buffer: wgpu::Buffer,
    font_buffer: wgpu::Buffer,

    bind_group: BindGroup,
    params_buffer: Buffer,
}

impl DisplayRenderer {
    pub async fn new(window: Arc<Window>) -> Result<Self, String> {
        // wgpu's entry point.
        let instance = wgpu::Instance::default();

        // Connect wgpu to this window.
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("creating surface: {e}"))?;

        // Find a graphics adapter that can draw to this surface.
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("finding graphics adapter: {e}"))?;

        // Ask the adapter for the GPU device and command queue.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| format!("requesting device: {e}"))?;

        let size = window.inner_size();
        let capabilities = surface.get_capabilities(&adapter);

        let format = capabilities
            .formats
            .first()
            .copied()
            .ok_or("surface has no supported formats")?;

        let present_mode = capabilities
            .present_modes
            .first()
            .copied()
            .ok_or("surface has no supported present modes")?;

        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or("surface has no supported alpha modes")?;

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        device.on_uncaptured_error(Arc::new(|error| {
            eprintln!("Uncaptured wgpu error:\n{error}");
        }));

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("LCD shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("render.wgsl").into()),
        });

        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);

        let compilation_info = pollster::block_on(shader.get_compilation_info());
        println!("Shader compilation info:\n{compilation_info:#?}");

        if let Some(error) = pollster::block_on(error_scope.pop()) {
            eprintln!("Validation error:\n{error}");
        }



        let targets = [Some(wgpu::ColorTargetState {
            format: surface_config.format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })];

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("LCD pipeline"),
            layout: None, // This shader has no bind groups yet.
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        });

        use wgpu::util::DeviceExt;

        // `params` is your Rust LCDParams value.
        let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("LCD params"),
            contents: bytemuck::bytes_of(&lcd::PARAMS),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let text_codes: Vec<u32> = vec![65 as u32; 80];

        // Storage buffers must contain u32 words. Pack the font bytes into words,
        // padding the final word if the byte count isn't divisible by 4.
        let font_words: Vec<u32> = FONT_1
            .chunks(4)
            .map(|chunk| {
                let mut bytes = [0u8; 4];
                bytes[..chunk.len()].copy_from_slice(chunk);
                u32::from_le_bytes(bytes)
            })
            .collect();
        
        let font_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Font buffer"),
            contents: bytemuck::cast_slice(&font_words),
            usage: wgpu::BufferUsages::STORAGE,
        });

        let text_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Text buffer"),
            size: (80 * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });


        // The shader's @group(0) @binding(0) tells the pipeline which
        // bind-group layout to use here.
        let bind_group_layout = pipeline.get_bind_group_layout(0);

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("LCD params bind group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: font_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: text_buffer.as_entire_binding(),
                }
            ],
        });


        surface.configure(&device, &surface_config);

        Ok(Self {
            window,
            surface,
            device,
            queue,
            surface_config,
            pipeline,
            bind_group,
            params_buffer,
            font_buffer,
            text_buffer
        })
    }

    pub fn render(&mut self, frames: &Vec<LCDFrame>) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,

            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return,

            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                return;
            }

            wgpu::CurrentSurfaceTexture::Lost => {
                // Skip this frame for now. Surface recreation can be added
                // if this happens persistently.
                return;
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("LCD render encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("LCD render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.05,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            let (x, y, width, height) = aspect_viewport(
                self.surface_config.width,
                self.surface_config.height,
                LCD_ASPECT_RATIO,
            );

            // Put this before your future pipeline/buffer setup and draw calls.
            render_pass.set_viewport(x, y, width, height, 0.0, 1.0);

            let text: Vec<u8> = frames[0].text.into();
            let codes: Vec<u32> = text
                .iter()
                .map(|&code| u32::from(code))
                .collect();
            self.queue.write_buffer(
                &self.text_buffer,
                0,
                bytemuck::cast_slice(&codes),
            );

            // Later, draw the LCD here.
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }

        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }


    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.device, &self.surface_config);
    }

}