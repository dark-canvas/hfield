extern crate sdl2;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

pub mod pcx;
mod keyboard;

use pcx::Pcx;
use keyboard::Keyboard;

fn event_loop() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("rust-sdl2 demo: Events", 800, 600)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

    canvas.set_draw_color(Color::RGB(255, 0, 0));
    canvas.clear();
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

        canvas.clear();
        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 30));
        // The rest of the game loop goes here...
    }

    Ok(())
}

fn main() {
    println!("Hello, world!");

    let cmap : Pcx = Pcx::new("cmap.pcx");
    let emap : Pcx = Pcx::new("emap.pcx");
    println!("{:?}", cmap.get_header());
    println!("{:?}", emap.get_header());

    let mut sine: [f64; 360] = [0.0; 360];
    let mut cosine: [f64; 360] = [0.0; 360];

    for i in 0..360 {
        /*
        sine[i]   = int(sin(i*2*3.141592/256.0)*256);
        cosine[i] = int(cos(i*2*3.1415692/256.0)*256);
        */
        let angle_radians = (i as f64) * std::f64::consts::PI / 180.0;
        sine[i]   = angle_radians.sin();
        cosine[i] = angle_radians.cos();

        println!("{} sine {} cosine {}", i, sine[i], cosine[i])
    }

    event_loop();
}