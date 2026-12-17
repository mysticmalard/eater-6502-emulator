use std::sync::Arc;

use winit::{application::ApplicationHandler, event_loop::ActiveEventLoop, window::{Window, WindowAttributes}};

use crate::hardware::lcd::{LCD, LCDFrame};

pub struct App {
    renderer: Option<DisplayRenderer>,
    window: Option<Arc<Window>>,
}

impl App {
    pub fn new() -> Self {
        Self { renderer: None, window: None }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default().with_title("LCD emulator"))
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
        todo!()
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
    // pipeline: wgpu::RenderPipeline,
    // text_buffer: wgpu::Buffer,
    // font_buffer: wgpu::Buffer,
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

        surface.configure(&device, &surface_config);

        Ok(Self {
            window,
            surface,
            device,
            queue,
            surface_config,
        })
    }

    pub fn render(&mut self, frame: &LCDFrame) {
        // 1. Copy `frame.text` and display settings into GPU buffer(s).
        // 2. Get the current surface texture.
        // 3. Begin a render pass.
        // 4. Set the pipeline and buffers.
        // 5. Draw the 20 × 2 character cells.
        // 6. Submit commands and present the frame.
        todo!()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // Update surface_config dimensions and reconfigure the surface.
        todo!()
    }
}