use crate::{
    controls::{Page, Session},
    pixel::Stage,
    sound::Mixer,
    touch::TouchPad,
    view::Painter,
};
pub use glam::Vec2;
use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    keyboard::PhysicalKey,
    window::{CursorGrabMode,Window, WindowId},
};
pub use winit::{event::MouseButton, keyboard::KeyCode};
#[derive(Clone)]
pub struct ButtonInput<K> {
    held: Vec<K>,
    pub taps: Vec<K>,
    up: Vec<K>,
}
impl<K> Default for ButtonInput<K> {
    fn default() -> Self {
        Self {
            held: vec![],
            taps: vec![],
            up: vec![],
        }
    }
}
impl<K: Copy + PartialEq> ButtonInput<K> {
    pub fn pressed(&self, k: K) -> bool {
        self.held.contains(&k)
    }
    pub fn just_pressed(&self, k: K) -> bool {
        self.taps.contains(&k)
    }
    pub fn just_released(&self, k: K) -> bool {
        self.up.contains(&k)
    }
    pub fn clear_just_pressed(&mut self, k: K) {
        self.taps.retain(|&x| x != k)
    }
    pub fn press(&mut self, k: K) {
        if !self.pressed(k) {
            self.held.push(k);
            self.taps.push(k)
        }
    }
    pub fn release(&mut self, k: K) {
        self.held.retain(|&x| x != k);
        self.up.push(k)
    }
    fn set(&mut self, k: K, state: ElementState) {
        if state == ElementState::Pressed {
            self.press(k)
        } else {
            self.release(k)
        }
    }
    pub fn clear(&mut self) {
        self.taps.clear();
        self.up.clear()
    }
    pub fn mapped(&self, f: impl Fn(K) -> K) -> Self {
        let map = |v: &[K]| v.iter().copied().map(&f).collect::<Vec<_>>();
        Self {
            held: map(&self.held),
            taps: map(&self.taps),
            up: map(&self.up),
        }
    }
}
#[derive(Default)]
pub struct Screen {
    pub focused: bool,
    size: Vec2,
    cursor: Option<Vec2>,
}
impl Screen {
    pub fn size(&self) -> Vec2 {
        self.size
    }
    pub fn cursor_position(&self) -> Option<Vec2> {
        self.cursor
    }
    pub fn width(&self) -> f32 {
        self.size.x
    }
    pub fn height(&self) -> f32 {
        self.size.y
    }
}
struct Desktop {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    _context: softbuffer::Context<Rc<Window>>,
    stage: Stage,
    ui: Painter,
    audio: Mixer,
    last: Instant,grabbed:bool,
}
#[derive(Default)]
pub struct App {
    desktop: Option<Desktop>,
    session: Session,
    screen: Screen,
    keys: ButtonInput<KeyCode>,
    mouse: ButtonInput<MouseButton>,
    touches: HashMap<u64, Vec2>,
    pad: TouchPad,
}
impl Desktop{fn grab(&mut self,want:bool){if want==self.grabbed{return;}if want{self.grabbed=self.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_|self.window.set_cursor_grab(CursorGrabMode::Confined)).is_ok();}else{let _=self.window.set_cursor_grab(CursorGrabMode::None);self.grabbed=false;}self.window.set_cursor_visible(!self.grabbed);}}
impl ApplicationHandler for App {
fn device_event(&mut self,_:&ActiveEventLoop,_:winit::event::DeviceId,event:winit::event::DeviceEvent){if self.screen.focused&&self.session.page==Page::Play{if let winit::event::DeviceEvent::MouseMotion{delta:(dx,_)}=event{self.session.camera.motion(dx,self.session.cfg.turn_rate);}}}
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.desktop.is_some() {
            return;
        }
        let window = Rc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("Echo of Ryan  /  Riverton  —  Native v7")
                    .with_fullscreen(Some(winit::window::Fullscreen::Borderless(None)))
                    .with_inner_size(winit::dpi::LogicalSize::new(1152, 648)),
            )
            .expect("window"),
        );
        let context = softbuffer::Context::new(window.clone()).expect("display");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("surface");
        self.session.cfg = crate::settings::Config::load();
        self.session.weather = self.session.cfg.rain;
        self.session.effects = self.session.cfg.filter;
        self.session.volume = self.session.cfg.levels[0] as f32 / 10.;
        self.screen.focused = window.has_focus();
        self.desktop = Some(Desktop {
            window,
            surface,
            _context: context,
            stage: Stage::new(),
            ui: Painter::new(),
            audio: Mixer::new(),
            last: Instant::now(),grabbed:false,
        });
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(d) = &self.desktop {
            let due = d.last + Duration::from_millis(if self.screen.focused { 16 } else { 50 });
            if Instant::now() >= due {
                d.window.request_redraw();
                el.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(16),
                ));
            } else {
                el.set_control_flow(ControlFlow::WaitUntil(due));
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(d) = self.desktop.as_mut() else {
            return;
        };
        match e {
            WindowEvent::CloseRequested => {d.grab(false);el.exit()},
            WindowEvent::Focused(f) => {
                self.screen.focused = f;
                if !f {d.grab(false);d.window.set_cursor_visible(true);self.session.camera.stop();
                    self.keys.clear();
                    self.keys = Default::default();
                    self.mouse = Default::default();
                    self.touches.clear();
                    self.screen.cursor = None;
                    self.session.drag = None;
                    self.session.dragging = false;
                }
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    self.keys.set(k, event.state)
                }
            }
            WindowEvent::MouseInput { state, button, .. } => self.mouse.set(button, state),
            WindowEvent::CursorMoved { position, .. } => {
                self.screen.cursor = Some(Vec2::new(position.x as f32, position.y as f32))
            }
            WindowEvent::CursorLeft { .. } => self.screen.cursor = None,
            WindowEvent::Touch(t) => {
                self.pad.active = true;
                if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    self.touches.remove(&t.id);
                } else {
                    self.touches
                        .insert(t.id, Vec2::new(t.location.x as f32, t.location.y as f32));
                }
            }
            WindowEvent::RedrawRequested => {
                if self.keys.just_pressed(KeyCode::F11) {
                    d.window.set_fullscreen(if d.window.fullscreen().is_none() {
                        Some(winit::window::Fullscreen::Borderless(None))
                    } else {
                        None
                    });
                }
                let now = Instant::now();
                let dt = (now - d.last).as_secs_f32().min(0.075);
                d.last = now;
                let size = d.window.inner_size();
                let (Ok(w), Ok(h)) = (
                    std::num::NonZeroU32::try_from(size.width),
                    std::num::NonZeroU32::try_from(size.height),
                ) else {
                    return;
                };
                self.screen.size = Vec2::new(size.width as f32, size.height as f32);
                self.pad
                    .collect(&self.touches, self.screen.size, self.session.page);
                let old = (self.session.page, self.session.row);
                crate::controls::update(
                    &mut self.session,
                    dt,
                    &self.keys,
                    &self.pad,
                    &self.mouse,
                    &self.screen,
                );
                self.keys.clear();
                self.mouse.clear();
                let s = &mut self.session;
                let active=self.screen.focused&&s.page==Page::Play;d.grab(active);if !active{s.camera.stop();}s.pointer = if s.page==Page::Play{None}else{self
                    .screen
                    .cursor
                    .map(|pos| {
                        (pos - self.screen.size * 0.5) / s.scale.max(0.01) + Vec2::new(640., 360.)
                    })
                    .filter(|p| (0.0..1280.).contains(&p.x) && (0.0..720.).contains(&p.y))};
                d.window.set_cursor_visible(!active&&s.pointer.is_none());
                let pointed = s.pointer.and_then(|p| s.hover(p));
                for (n, v) in s.zoom.iter_mut().enumerate() {
                    *v += ((if pointed == Some(n) { 1. } else { 0. }) - *v)
                        * (1. - (-dt * 17.).exp());
                }
                d.audio
                    .tick(s, dt, old != (s.page, s.row) && s.page != Page::Play);
                if d.surface.resize(w, h).is_err() {
                    return;
                }
                let Ok(mut buf) = d.surface.buffer_mut() else {
                    return;
                };
                let scene = d.stage.render(s);
                d.ui.paint(
                    s,
                    &self.pad,
                    scene,
                    &mut buf,
                    size.width as usize,
                    size.height as usize,
                );
                let _ = buf.present();
            }
            _ => {}
        }
    }
}
