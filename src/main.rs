extern crate sdl2;
extern crate exr;
extern crate half;

use std::io::{BufReader};
use std::fs::File;
use exr::block::reader::ChunksReader;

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

    let mut land: HField = HField::new_from_pcx("emap.pcx", "cmap.pcx");

    event_loop(&mut land);

    // try to load some EXR files...

    // hmap is greyscale 32-bit linear floating point...
    let hmap_file = "./maps/Rocky Land and Rivers/Height Map.exr";
    // cmap is RGB colour linear 32-bit floating point...
    let cmap_file = "./maps/Rocky Land and Rivers/Diffuse.exr";

    exr_test(cmap_file);
    exr_test(hmap_file);
}

fn exr_test(file: &str) {
    use exr::prelude::*;

    let file = BufReader::new(
        File::open(file).expect("couldn't open file")
    );


    // -- the following structs will hold the collected data from the image --

    /// Collect averages for each layer in the image
    #[derive(Debug)]
    struct Layer {
        #[allow(unused)] // note: is used in Debug impl
        layer_name: Option<Text>,

        //data_window: IntegerBounds,

        /// Collect one average float per channel in the layer
        channels: Vec<Channel>,
    }

    /// A single channel in the layer, holds a single average value
    #[derive(Debug)]
    struct Channel {
        #[allow(unused)] // note: is used in Debug impl
        channel_name: Text,

        sample_type: SampleType, // f32, u32, or f16
        //average: f32,
        data: Vec<f32>,
    }

    let start_time = ::std::time::Instant::now();


    // -- read the file, summing up the average pixel values --

    // start reading the file, extracting the meta data of the image
    let reader = exr::block::read(file, true).unwrap();

    // print progress only if it advances more than 1%
    let mut current_progress_percentage = 0;

    // create the empty data structure that will collect the analyzed results,
    // based on the extracted meta data of the file
    let mut averages = reader.headers().iter()
        // create a layer for each header in the file
        .map(|header| Layer {
            layer_name: header.own_attributes.layer_name.clone(),
            //data_window: header.data_window(),

            // create a averaging channel for each channel in the file
            channels: header.channels.list.iter()
                .map(|channel| Channel {
                    channel_name: channel.name.clone(),
                    sample_type: channel.sample_type,
                    //average: 0.0,
                    data: Vec::with_capacity(header.data_window().size.area())
                })
                .collect()
        })
        .collect::<Vec<_>>();

    // create a reader that loads only relevant chunks from the file, and also prints something on progress
    let reader = reader

        // do not worry about multi-resolution levels or deep data
        .filter_chunks(true, |meta_data, tile, block| {
            let header = &meta_data.headers[block.layer];
            !header.deep && tile.is_largest_resolution_level()
        }).unwrap()

        .on_progress(|progress|{
            let new_progress = (progress * 100.0) as usize;
            if new_progress != current_progress_percentage {
                current_progress_percentage = new_progress;
                println!("progress: {}%", current_progress_percentage)
            }
        });

    // read all pixel blocks from the image, decompressing in parallel
    reader.decompress_parallel(true, |meta_data, block|{
        let header = &meta_data.headers[block.index.layer];

        // collect all pixel values from the pixel block
        for line in block.lines(&header.channels) {
            let layer = &mut averages[line.location.layer];
            let channel = &mut layer.channels[line.location.channel];
            //let channel_sample_count = layer.data_window.size.area() as f32;

            // now sum the average based on the values in this line section of pixels
            match channel.sample_type {
                SampleType::F16 => for value in line.read_samples::<f16>() {
                    //channel.average += value?.to_f32() / channel_sample_count;
                    channel.data.push(value?.to_f32());
                },

                SampleType::F32 => for value in line.read_samples::<f32>() {
                    //println!("{}", value?);
                    //channel.average += value? / channel_sample_count;
                    channel.data.push(value?);
                },

                SampleType::U32 => for value in line.read_samples::<u32>() {
                    //channel.average += (value? as f32) / channel_sample_count;
                    channel.data.push(value? as f32);
                },
            }
        }

        Ok(())
    }).unwrap();

    //println!("average values: {:#?}", averages);

    // warning: highly unscientific benchmarks ahead!
    println!("\nprocessed file in {:?}s", start_time.elapsed().as_secs_f32());   
}