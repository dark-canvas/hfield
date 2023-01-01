extern crate sdl2;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
//use sdl2::pixels::Color;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;

use std::time::Duration;

mod pcx;
mod keyboard;
mod hfield;

//use pcx::Pcx;
use keyboard::Keyboard;
use hfield::HField;

fn event_loop(land: &HField) -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("rust-sdl2 demo: Events", 800, 600)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

    let texture_creator = canvas.texture_creator();

    let mut texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::RGB24, 256, 256)
        .map_err(|e| e.to_string())?;
    // Create a red-green gradient
    texture.with_lock(None, |buffer: &mut [u8], pitch: usize| {
        for y in 0..256 {
            for x in 0..256 {
                let offset = y * pitch + x * 3;
                buffer[offset] = x as u8;
                buffer[offset + 1] = y as u8;
                buffer[offset + 2] = 0;
            }
        }
    })?;


    //canvas.set_draw_color(Color::RGB(255, 0, 0));
    canvas.clear();    
    canvas.copy(&texture, None, Some(Rect::new(100, 100, 256, 256)))?;
    canvas.copy_ex(
        &texture,
        None,
        Some(Rect::new(450, 100, 256, 256)),
        30.0,
        None,
        false,
        false,
    )?;

    canvas.present();
    let mut event_pump = sdl_context.event_pump()?;

    let mut kb: Keyboard = Keyboard::new();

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

        land.render();
        canvas.clear();
        canvas.copy(&texture, None, Some(Rect::new(100, 100, 256, 256)))?;
        canvas.copy_ex(
            &texture,
            None,
            Some(Rect::new(450, 100, 256, 256)),
            30.0,
            None,
            false,
            false,
        )?;
        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 30));
        // The rest of the game loop goes here...
    }

    Ok(())
}

fn main() {
    println!("Hello, world!");

    let land: HField = HField::new("emap.pcx", "cmap.pcx");

    event_loop(&land);
}