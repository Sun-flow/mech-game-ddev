//! Spike: how long does a frame take with 1000s of instanced flat shapes?
//!
//! Throwaway code for a design question (context/design/rendering.md).
//! Nothing outside `spikes/` may depend on it.
//!
//! Opens a window, draws a growing number of units and projectiles for a few
//! seconds each with vertical sync off where the system allows it, prints a
//! table and exits by itself. `--low-power` asks for the power-saving graphics
//! device (usually the integrated one) instead of the fast one. `--offscreen`
//! draws into a texture with no window and waits for the device after every frame.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

const ARENA_W: f32 = 1680.0;
const ARENA_H: f32 = 960.0;
const WARM_UP: Duration = Duration::from_millis(1000);
const MEASURE: Duration = Duration::from_millis(3000);

/// (units, zoom). Each unit also has one projectile, so instances are twice the units.
const PHASES: [(usize, f32); 6] = [
    (2_000, 1.0),
    (5_000, 1.0),
    (10_000, 1.0),
    (20_000, 1.0),
    (5_000, 3.0),
    (50_000, 1.0),
];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance {
    pos: [f32; 2],
    half_size: [f32; 2],
    rot: [f32; 2],
    color: [u8; 4],
    shape_team: [u32; 2],
    health: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ViewUniform {
    scale: [f32; 2],
    offset: [f32; 2],
}

/// Fixed pseudo-random numbers, so every run draws the same scene.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

struct Unit {
    base: [f32; 2],
    half: f32,
    phase: f32,
    speed: f32,
    shape: u32,
    team: u32,
    health: f32,
}

fn make_units(count: usize) -> Vec<Unit> {
    let mut rng = Lcg(0x5EED);
    (0..count)
        .map(|index| {
            let team = (index % 2) as u32;
            let x = rng.next() * ARENA_W * 0.5 + if team == 0 { 0.0 } else { ARENA_W * 0.5 };
            Unit {
                base: [x, rng.next() * ARENA_H],
                half: 5.0 + rng.next() * 9.0,
                phase: rng.next() * 6.283,
                speed: 0.5 + rng.next() * 1.5,
                shape: (index % 5) as u32,
                team,
                health: 0.2 + rng.next() * 0.8,
            }
        })
        .collect()
}

const TEAM_COLORS: [[u8; 4]; 2] = [[230, 159, 0, 255], [86, 180, 233, 255]];

/// What the real renderer would do each frame: place every unit between two ticks.
fn fill_instances(units: &[Unit], time: f32, out: &mut Vec<Instance>) {
    out.clear();
    for unit in units {
        let angle = unit.phase + time * unit.speed;
        let (sin, cos) = angle.sin_cos();
        let pos = [unit.base[0] + cos * 12.0, unit.base[1] + sin * 12.0];
        out.push(Instance {
            pos,
            half_size: [unit.half, unit.half],
            rot: [cos, sin],
            color: TEAM_COLORS[unit.team as usize],
            shape_team: [unit.shape, unit.team],
            health: unit.health,
        });
        // One projectile per unit, flying across the arena.
        let travel = (time * 0.4 * unit.speed + unit.phase).fract();
        let direction = if unit.team == 0 { 1.0 } else { -1.0 };
        out.push(Instance {
            pos: [pos[0] + direction * travel * 400.0, pos[1]],
            half_size: [2.5, 2.5],
            rot: [1.0, 0.0],
            color: [255, 255, 255, 255],
            shape_team: [0, unit.team],
            health: 1.0,
        });
    }
}

struct Drawing {
    pipeline: wgpu::RenderPipeline,
    view_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    instance_buffer: wgpu::Buffer,
}

/// Everything that does not depend on a window, shared by the window run and `--offscreen`.
fn build_drawing(device: &wgpu::Device, format: wgpu::TextureFormat) -> Drawing {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("shapes"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shapes.wgsl").into()),
    });
    let view_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("view"),
        size: std::mem::size_of::<ViewUniform>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("view"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("view"),
        layout: &bind_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: view_buffer.as_entire_binding(),
        }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("shapes"),
        bind_group_layouts: &[Some(&bind_layout)],
        immediate_size: 0,
    });
    let attributes = wgpu::vertex_attr_array![
        0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Unorm8x4, 4 => Uint32x2, 5 => Float32
    ];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("shapes"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attributes,
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let max_instances = PHASES.iter().map(|phase| phase.0).max().unwrap() * 2;
    let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instances"),
        size: (max_instances * std::mem::size_of::<Instance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    Drawing { pipeline, view_buffer, bind_group, instance_buffer }
}

fn view_uniform(width: u32, height: u32, zoom: f32) -> ViewUniform {
    // Fit the arena to the target, keeping its proportions, then apply the zoom.
    let fit = (width as f32 / ARENA_W).min(height as f32 / ARENA_H) * zoom;
    let scale = [2.0 * fit / width as f32, -2.0 * fit / height as f32];
    ViewUniform { scale, offset: [-ARENA_W * 0.5 * scale[0], -ARENA_H * 0.5 * scale[1]] }
}

fn draw(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    pipeline: &wgpu::RenderPipeline,
    bind_group: &wgpu::BindGroup,
    instance_buffer: &wgpu::Buffer,
    instances: u32,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("shapes"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.05, g: 0.06, b: 0.08, a: 1.0 }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[]);
    pass.set_vertex_buffer(0, instance_buffer.slice(..));
    pass.draw(0..4, 0..instances);
}

/// No window: draw into a texture and wait for the graphics device after every frame.
/// A fallback, and the only mode that runs on a machine without a display.
fn run_offscreen(low_power: bool) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: if low_power {
            wgpu::PowerPreference::LowPower
        } else {
            wgpu::PowerPreference::HighPerformance
        },
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .expect("graphics adapter");
    let info = adapter.get_info();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("graphics device");
    let (width, height) = (1920u32, 1080u32);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let target = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let drawing = build_drawing(&device, format);
    let description = format!(
        "device type: {:?}, backend: {:?}, offscreen target: {width} x {height}, waiting for the device after every frame",
        info.device_type, info.backend
    );
    println!("{description}");
    let start = Instant::now();
    let mut instances = Vec::new();
    let mut results = Vec::new();
    for (phase, &(count, zoom)) in PHASES.iter().enumerate() {
        let units = make_units(count);
        let mut result = new_phase_result(phase);
        let phase_start = Instant::now();
        while phase_start.elapsed() < WARM_UP + MEASURE {
            let frame_start = Instant::now();
            fill_instances(&units, start.elapsed().as_secs_f32(), &mut instances);
            queue.write_buffer(&drawing.instance_buffer, 0, bytemuck::cast_slice(&instances));
            queue.write_buffer(
                &drawing.view_buffer,
                0,
                bytemuck::bytes_of(&view_uniform(width, height, zoom)),
            );
            let mut encoder = device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
            draw(
                &mut encoder,
                &target,
                &drawing.pipeline,
                &drawing.bind_group,
                &drawing.instance_buffer,
                instances.len() as u32,
            );
            queue.submit(Some(encoder.finish()));
            let cpu_ms = frame_start.elapsed().as_secs_f64() * 1000.0;
            device.poll(wgpu::PollType::wait_indefinitely()).expect("device poll");
            if phase_start.elapsed() >= WARM_UP {
                result.frame_ms.push(frame_start.elapsed().as_secs_f32() * 1000.0);
                result.frames += 1;
                result.cpu_ms_total += cpu_ms;
            }
        }
        results.push(result);
    }
    report(&description, &results);
}

struct PhaseResult {
    units: usize,
    zoom: f32,
    frames: usize,
    frame_ms: Vec<f32>,
    cpu_ms_total: f64,
}

struct Gfx {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    view_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    instance_buffer: wgpu::Buffer,
    description: String,
}

struct Run {
    phase: usize,
    units: Vec<Unit>,
    instances: Vec<Instance>,
    phase_start: Instant,
    last_frame: Instant,
    start: Instant,
    current: PhaseResult,
    results: Vec<PhaseResult>,
}

struct App {
    low_power: bool,
    gfx: Option<Gfx>,
    run: Option<Run>,
}

fn new_phase_result(phase: usize) -> PhaseResult {
    PhaseResult {
        units: PHASES[phase].0,
        zoom: PHASES[phase].1,
        frames: 0,
        frame_ms: Vec::new(),
        cpu_ms_total: 0.0,
    }
}

impl App {
    fn init(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title("render-speed spike (closes by itself)")
            .with_inner_size(PhysicalSize::new(1920, 1080))
            .with_resizable(false);
        let window = Arc::new(event_loop.create_window(attributes).expect("window"));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone()).expect("surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: if self.low_power {
                wgpu::PowerPreference::LowPower
            } else {
                wgpu::PowerPreference::HighPerformance
            },
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .expect("graphics adapter");
        let info = adapter.get_info();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("graphics device");

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let present_mode = [wgpu::PresentMode::Immediate, wgpu::PresentMode::Mailbox]
            .into_iter()
            .find(|mode| caps.present_modes.contains(mode))
            .unwrap_or(wgpu::PresentMode::Fifo);
        let format = caps.formats[0];
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            color_space: Default::default(),
        };
        surface.configure(&device, &config);

        let Drawing { pipeline, view_buffer, bind_group, instance_buffer } = build_drawing(&device, format);
        let description = format!(
            "device type: {:?}, backend: {:?}, window: {} x {}, presentation: {:?}",
            info.device_type, info.backend, config.width, config.height, present_mode
        );
        println!("{description}");
        let now = Instant::now();
        self.run = Some(Run {
            phase: 0,
            units: make_units(PHASES[0].0),
            instances: Vec::new(),
            phase_start: now,
            last_frame: now,
            start: now,
            current: new_phase_result(0),
            results: Vec::new(),
        });
        self.gfx = Some(Gfx {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            view_buffer,
            bind_group,
            instance_buffer,
            description,
        });
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(gfx), Some(run)) = (self.gfx.as_mut(), self.run.as_mut()) else { return };
        let now = Instant::now();
        let measuring = now.duration_since(run.phase_start) >= WARM_UP;
        if measuring {
            run.current.frame_ms.push(now.duration_since(run.last_frame).as_secs_f32() * 1000.0);
            run.current.frames += 1;
        }
        run.last_frame = now;

        if now.duration_since(run.phase_start) >= WARM_UP + MEASURE {
            let finished = std::mem::replace(&mut run.current, new_phase_result(0));
            run.results.push(finished);
            run.phase += 1;
            if run.phase == PHASES.len() {
                report(&gfx.description, &run.results);
                event_loop.exit();
                return;
            }
            run.units = make_units(PHASES[run.phase].0);
            run.current = new_phase_result(run.phase);
            run.phase_start = Instant::now();
            run.last_frame = run.phase_start;
        }

        let cpu_start = Instant::now();
        let time = run.start.elapsed().as_secs_f32();
        fill_instances(&run.units, time, &mut run.instances);
        gfx.queue.write_buffer(&gfx.instance_buffer, 0, bytemuck::cast_slice(&run.instances));

        let view = view_uniform(gfx.config.width, gfx.config.height, PHASES[run.phase].1);
        gfx.queue.write_buffer(&gfx.view_buffer, 0, bytemuck::bytes_of(&view));

        let frame = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                gfx.surface.configure(&gfx.device, &gfx.config);
                return;
            }
            _ => return,
        };
        let target = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gfx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        draw(
            &mut encoder,
            &target,
            &gfx.pipeline,
            &gfx.bind_group,
            &gfx.instance_buffer,
            run.instances.len() as u32,
        );
        gfx.queue.submit(Some(encoder.finish()));
        if measuring {
            run.current.cpu_ms_total += cpu_start.elapsed().as_secs_f64() * 1000.0;
        }
        gfx.window.pre_present_notify();
        gfx.queue.present(frame);
    }
}

fn report(description: &str, results: &[PhaseResult]) {
    println!("--- report ---");
    println!("{description}");
    println!("units | instances | zoom | frames | mean ms | median ms | p99 ms | max ms | frames/s | cpu ms per frame");
    for result in results {
        let mut sorted = result.frame_ms.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if sorted.is_empty() {
            println!("{} | no frames measured", result.units);
            continue;
        }
        let mean = sorted.iter().sum::<f32>() / sorted.len() as f32;
        let median = sorted[sorted.len() / 2];
        let p99 = sorted[(sorted.len() * 99 / 100).min(sorted.len() - 1)];
        let max = sorted[sorted.len() - 1];
        println!(
            "{} | {} | {:.0}x | {} | {:.3} | {:.3} | {:.3} | {:.3} | {:.0} | {:.3}",
            result.units,
            result.units * 2,
            result.zoom,
            result.frames,
            mean,
            median,
            p99,
            max,
            1000.0 / mean,
            result.cpu_ms_total / result.frames as f64
        );
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_none() {
            self.init(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    gfx.config.width = size.width.max(1);
                    gfx.config.height = size.height.max(1);
                    gfx.surface.configure(&gfx.device, &gfx.config);
                }
            }
            WindowEvent::RedrawRequested => {
                self.frame(event_loop);
                if let Some(gfx) = self.gfx.as_ref() {
                    gfx.window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gfx) = self.gfx.as_ref() {
            gfx.window.request_redraw();
        }
    }
}

fn main() {
    let low_power = std::env::args().any(|arg| arg == "--low-power");
    if std::env::args().any(|arg| arg == "--offscreen") {
        run_offscreen(low_power);
        return;
    }
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App { low_power, gfx: None, run: None };
    event_loop.run_app(&mut app).expect("run");
}
