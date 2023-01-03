extern crate sdl2;

use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;

use std::time::SystemTime;

mod pcx;
mod keyboard;
mod hfield;

use keyboard::Keyboard;
use hfield::HField;

static WIN_WIDTH: usize = 800;
static WIN_HEIGHT: usize = 600;

fn event_loop(land: &mut HField) -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("hfield demo", WIN_WIDTH as u32, WIN_HEIGHT as u32)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

    let texture_creator = canvas.texture_creator();

    let mut texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::RGB24, WIN_WIDTH as u32, WIN_HEIGHT as u32)
        .map_err(|e| e.to_string())?;

    let mut event_pump = sdl_context.event_pump()?;

    let mut kb: Keyboard = Keyboard::new();

    let mut frames: u64 = 0;
    let start_time = SystemTime::now();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                // SDL2 keycodes use up a lot of the i32 types bit range, but the scan codes are generally 8 bit:
                // https://deskthority.net/wiki/Scancode and so fit nicely into our key state array
                Event::KeyDown { scancode: Some(scancode), .. } => {
                    kb.key_down(scancode as usize);
                },
                Event::KeyUp { scancode: Some(scancode), .. } => {
                    kb.key_up(scancode as usize);
                },
                // skip mouse motion intentionally because of the verbose it might cause.
                Event::MouseMotion { .. } => {}
                e => {
                    println!("{:?}", e);
                }
            }
        }

        if kb.is_key_pressed(Scancode::Left as usize) {
            land.turn_left();
        }
        if kb.is_key_pressed(Scancode::Right as usize) {
            land.turn_right()
        }
        if kb.is_key_pressed(Scancode::Up as usize) {
            land.speed_up();
        } else {
            land.stop();
        }

        texture.with_lock(None, |buffer: &mut [u8], pitch: usize| {
            land.render(buffer, WIN_WIDTH, WIN_HEIGHT, pitch);
        })?;

        // Copy the whole texture to the canvas...
        canvas.copy(&texture, None, None)?;
        canvas.present();

        frames += 1;
    }

    let end_time = SystemTime::now();

    let time_delta = end_time
        .duration_since(start_time)
        .expect("Time went backwards");
    
    let frames_per_second = frames / time_delta.as_secs();

    println!("Frames {} in {} seconcds -> {} fps", frames, time_delta.as_secs(), frames_per_second);

    Ok(())
}

fn main() {
    println!("Hello, world!");

    let mut land: HField = HField::new("emap.pcx", "cmap.pcx");

    event_loop(&mut land);
}