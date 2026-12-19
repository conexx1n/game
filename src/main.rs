mod body;
mod camera;
mod city;
mod controls;
mod districts;
mod ecology;
mod items;
mod obstacles;
mod pixel;
mod runtime;
mod save;
mod settings;
mod sim;
mod sound;
mod story;
mod survival;
#[cfg(test)]
mod tests;
mod touch;
mod view;
mod wildlife;
mod world;
fn main() -> Result<(), winit::error::EventLoopError> {
    let events = winit::event_loop::EventLoop::new()?;
    events.run_app(&mut runtime::App::default())
}
