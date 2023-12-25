extern crate sdl2;
extern crate exr;
extern crate half;


use itertools::izip;

use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;

use std::time::SystemTime;

mod pcx;
mod exr_loader;
mod keyboard;
mod hfield;
mod sine_cosine_table;
mod arc_helper;

use keyboard::Keyboard;
use hfield::HField;

use crate::hfield::Colour;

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

    //let mut land: HField = HField::new_from_pcx("emap.pcx", "cmap.pcx");
    //event_loop(&mut land);

    // try to load some EXR files...

    // NOTE: This is currently using heightmap data from:
    // https://www.motionforgepictures.com/height-maps/
    // Download the "Great Lakes" heightmap and place in the following location to use...

    // hmap and bmap are greyscale 32-bit linear floating point...
    // not quite sure how I'm supposed to combine these, though; the bump map is supposed to be used for the texture, 
    // but my engine doesn't currently have that kind of support...
    let hmap_file = "./maps/Great Lakes/Height Map.exr"; //"./maps/Rocky Land and Rivers/Height Map.exr";
    //let bmap_file = "./maps/Rocky Land and Rivers/Bump Map for Material.exr";
    // cmap is RGB colour linear 32-bit floating point...
    let cmap_file = "./maps/Great Lakes/Diffuse Map.exr"; //"./maps/Rocky Land and Rivers/Diffuse.exr";

    let cmap_exr = exr_loader::exr_test(cmap_file);
    let hmap_exr = exr_loader::exr_test(hmap_file);
    //let bmap_exr = exr_loader::exr_test(bmap_file);

    // we only expect the hmap to have a single layer with a single channel...
    if hmap_exr.len() > 1 {
        println!("hmap has too many layers: {}", hmap_exr.len())
    }
    if hmap_exr[0].channels.len() > 1 {
        println!("hmap has too many channels: {}", hmap_exr[0].channels.len())
    }

    // Scale the data up to create decent hills
    let hmap : Vec<u16> = hmap_exr[0].channels[0].data.iter().map(|sample| { (sample * 20000.0) as u16 }).collect();
    /*
    let hmap2 : Vec<u16> = bmap_exr[0].channels[0].data.iter().map(|sample| { (sample * 256.0) as u16 }).collect();
    let mut hmap : Vec<u16> =  Vec::with_capacity(hmap1.capacity());
    for (m1, m2) in izip!(&hmap1, &hmap2) {
        hmap.push(m1 + m2);
    }
    */

    //println!("hmap {:?}", hmap);

    if cmap_exr.len() > 1 {
        println!("cmap has too many layers: {}", cmap_exr.len())
    }
    if cmap_exr[0].channels.len() != 3 {
        println!("cmap has expected channel count: {}", cmap_exr[0].channels.len())
    }

    let red_channel = exr_loader::get_channel(&cmap_exr[0].channels, "R").unwrap();
    let green_channel = exr_loader::get_channel(&cmap_exr[0].channels, "G").unwrap();
    let blue_channel = exr_loader::get_channel(&cmap_exr[0].channels, "B").unwrap();

    let mut cmap: Vec<Colour> = Vec::with_capacity(hmap.capacity());
    let gamma_bump : f32 = 1.0;
    for (r, g, b) in izip!(&red_channel, &green_channel, &blue_channel) {
        cmap.push(Colour { 
            r: (r * gamma_bump * 256.0) as u8, 
            g: (g * gamma_bump * 256.0) as u8, 
            b: (b * gamma_bump * 256.0) as u8 });
    }

    // TODO: extract actual width/height
    let mut land: HField = HField::new(hmap, cmap, 2048, 2048);

    event_loop(&mut land);



}
