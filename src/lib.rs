#![feature(bigint_helper_methods)]

use std::collections::HashSet;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoopBuilder},
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};

mod defaults;
mod float;
mod fps_balancer;
mod gpu;
mod primitives;
mod timer;
mod view_state;

use crate::gpu::{ColorParams, GpuContext};
use crate::primitives::{Dimensions, Point};
use crate::view_state::ViewState;

#[derive(Debug, Default)]
struct InputState {
    modifiers: winit::keyboard::ModifiersState,
    pointer: Option<Point>,
    grab: HashSet<DeviceId>,
}

#[allow(unused, reason = "waiting for a GUI implementation")]
#[derive(Debug)]
enum UserEvent {
    RenderNeedsPolling,
    ViewScaleFactorChanged(f64),
    PositionReset,
    PrecisionChanged(usize),
    MaxDepthChanged(u32),
    ColorChanged(ColorParams),
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub async fn run() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env_logger::init();
    }
    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        console_log::init().expect("could not initialize logger");
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event()
        .build()
        .unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let event_loop_proxy = event_loop.create_proxy();

    #[allow(unused_mut)]
    let mut builder = WindowBuilder::new();

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use winit::platform::web::WindowBuilderExtWebSys;
        let canvas = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("mandelbrot-canvas")
            .unwrap()
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap();
        builder = builder.with_canvas(Some(canvas));
    }
    let window = builder.with_title("Mandelbrot").build(&event_loop).unwrap();

    let mut view_state = {
        let window_size = window.inner_size();
        ViewState::default(
            Dimensions::new_nonzero(window_size.width, window_size.height),
            window.scale_factor(),
            defaults::PRECISION_BITS,
        )
    };

    let mut input_state = InputState::default();

    let default_colors = ColorParams {
        depth_exp: 0.3,
        shift: 0.0,
        cutoff: 0.2,
        buffer: 20,
    };
    let mut gpu_context = match GpuContext::new(
        &window,
        view_state.dimensions(),
        view_state.scale_factor(),
        view_state.coords(),
        30.0,
        defaults::MAX_DEPTH,
        default_colors,
    )
    .await
    {
        Ok(context) => context,
        Err(e) => {
            log::error!("Unable to initialize a GPU context: {:?}", e);

            #[cfg(target_arch = "wasm32")]
            {
                let root = web_sys::window()
                    .unwrap()
                    .document()
                    .unwrap()
                    .get_element_by_id("root")
                    .unwrap();
                root.set_inner_html(&format!(
                    "<h3>This browser doesn't have WebGPU support yet</h3>\n<p>detailed error: {}</p>",
                    e
                ));
            }

            return;
        }
    };

    event_loop
        .run(|event, elwt| {
            match event {
                Event::WindowEvent { event, .. } => {
                    match &event {
                        WindowEvent::CloseRequested
                        | WindowEvent::KeyboardInput {
                            event:
                                KeyEvent {
                                    state: ElementState::Pressed,
                                    physical_key: PhysicalKey::Code(KeyCode::Escape),
                                    ..
                                },
                            ..
                        } => elwt.exit(),
                        WindowEvent::ModifiersChanged(modifiers) => {
                            input_state.modifiers = modifiers.state();
                        }
                        WindowEvent::Resized(new_size) => {
                            let dimensions =
                                Dimensions::new_nonzero(new_size.width, new_size.height);
                            view_state.set_dimensions(dimensions);
                            gpu_context.resize_and_update_params(
                                dimensions,
                                view_state.scale_factor(),
                                view_state.coords().clone(),
                            );

                            window.request_redraw();
                        }
                        WindowEvent::ScaleFactorChanged { .. } => {}
                        WindowEvent::TouchpadMagnify { delta, .. } => {
                            view_state.zoom_with_anchor(*delta as f32, input_state.pointer);
                            gpu_context.update_params(view_state.coords().clone());
                            window.request_redraw();
                        }
                        WindowEvent::MouseWheel {
                            delta: scroll_delta,
                            ..
                        } => {
                            let delta = match scroll_delta {
                                MouseScrollDelta::LineDelta(_, delta) => *delta,
                                MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition {
                                    x: _,
                                    y: delta,
                                }) => (*delta / 500.0) as f32,
                            };
                            if delta != 0.0 {
                                view_state.zoom_with_anchor(delta, input_state.pointer);
                                gpu_context.update_params(view_state.coords().clone());
                                window.request_redraw();
                            }
                        }
                        WindowEvent::MouseInput {
                            device_id,
                            state: ElementState::Pressed,
                            button: MouseButton::Left,
                        } => {
                            input_state.grab.insert(*device_id);
                        }
                        WindowEvent::CursorMoved {
                            device_id: _,
                            position,
                        } => {
                            let new_position = Point {
                                x: position.x as f32,
                                y: position.y as f32,
                            };
                            if !input_state.grab.is_empty() {
                                if let Some(old_position) = &input_state.pointer {
                                    let delta_x = new_position.x - old_position.x;
                                    let delta_y = new_position.y - old_position.y;
                                    if delta_x.abs() >= 0.05 || delta_y.abs() >= 0.05 {
                                        view_state.move_by_screen_delta(delta_x, delta_y);
                                        gpu_context.update_params(view_state.coords().clone());

                                        window.request_redraw();
                                    }
                                }
                            }
                            input_state.pointer = Some(new_position);
                        }
                        WindowEvent::CursorLeft { device_id } => {
                            input_state.grab.remove(device_id);
                            input_state.pointer = None;
                        }
                        WindowEvent::MouseInput {
                            device_id,
                            state: ElementState::Released,
                            button: MouseButton::Left,
                        } => {
                            input_state.grab.remove(device_id);
                        }
                        WindowEvent::Touch(_touch) => {
                            todo!("Handle touch")
                        }
                        WindowEvent::ThemeChanged(_os_theme) => {}
                        WindowEvent::RedrawRequested => match gpu_context.render() {
                            Ok(()) => {
                                event_loop_proxy
                                    .send_event(UserEvent::RenderNeedsPolling)
                                    .expect("Event loop closed");
                            }
                            Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                            Err(e) => log::warn!("Render error: {:?}", e),
                        },
                        _ => {}
                    };
                }
                Event::UserEvent(event) => match event {
                    UserEvent::ViewScaleFactorChanged(scale_factor) => {
                        view_state.set_scale_factor(scale_factor);
                        gpu_context.resize_and_update_params(
                            view_state.dimensions(),
                            view_state.scale_factor(),
                            view_state.coords().clone(),
                        );
                        window.request_redraw();
                    }

                    UserEvent::PositionReset => {
                        view_state.reset();
                        gpu_context.update_params(view_state.coords().clone());
                        window.request_redraw();
                    }

                    UserEvent::PrecisionChanged(precision) => {
                        view_state.set_precision(precision);
                        gpu_context.update_params(view_state.coords().clone());
                        window.request_redraw();
                    }

                    UserEvent::MaxDepthChanged(max_depth) => {
                        gpu_context.set_max_depth(max_depth);
                    }

                    UserEvent::ColorChanged(colors) => {
                        gpu_context.set_color(colors);
                    }

                    UserEvent::RenderNeedsPolling => match gpu_context.poll() {
                        wgpu::PollStatus::QueueEmpty | wgpu::PollStatus::WaitSucceeded => {
                            window.request_redraw()
                        }
                        wgpu::PollStatus::Poll => {
                            event_loop_proxy
                                .send_event(UserEvent::RenderNeedsPolling)
                                .expect("Event loop closed");
                        }
                    },
                },
                _ => {}
            };
        })
        .unwrap();
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct Opaque {
    view_state: ViewState,
    ctx: GpuContext<'static>,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl Opaque {
    pub async fn render(&mut self) {
        self.ctx.render().unwrap();
        log::info!("got this: {:?}", self.view_state);
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn init_from_canvas(canvas: web_sys::HtmlCanvasElement) -> Opaque {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    console_log::init().expect("could not initialize logger");
    log::debug!("Logger initialized");

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event()
        .build()
        .unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let view_state = {
        ViewState::default(
            Dimensions::new_nonzero(canvas.client_width() as u32, canvas.client_height() as u32),
            1.0,
            defaults::PRECISION_BITS,
        )
    };
    log::info!("view state: {view_state:?}");
    let default_colors = ColorParams {
        depth_exp: 0.3,
        shift: 0.0,
        cutoff: 0.2,
        buffer: 20,
    };
    let ctx = GpuContext::new(
        wgpu::SurfaceTarget::Canvas(canvas),
        view_state.dimensions(),
        view_state.scale_factor(),
        view_state.coords(),
        30.0,
        defaults::MAX_DEPTH,
        default_colors,
    )
    .await
    .unwrap();

    Opaque { view_state, ctx }
}
