use exr::prelude::*;

use std::io::{BufReader};
use std::fs::File;
use exr::block::reader::ChunksReader;

/// Collect averages for each layer in the image
#[derive(Debug)]
pub struct Layer {
    #[allow(unused)] // note: is used in Debug impl
    pub layer_name: Option<Text>,

    //data_window: IntegerBounds,

    /// Collect one average float per channel in the layer
    pub channels: Vec<Channel>,
}

/// A single channel in the layer, holds a single average value
#[derive(Debug)]
pub struct Channel {
    #[allow(unused)] // note: is used in Debug impl
    pub channel_name: Text,

    pub sample_type: SampleType, // f32, u32, or f16
    //average: f32,
    pub data: Vec<f32>,
}

// TODO: add a lifetime here, and return a reference, to avoid the (*GIANT*) copy...
pub fn get_channel(channels: &Vec<Channel>, name: &str) -> Option<Vec<f32>> {
    for channel in channels {
        if channel.channel_name.eq_case_insensitive(name) {
            return Some(channel.data.clone());
        }
    }
    return None
}

pub fn exr_test(file: &str) -> Vec<Layer> {
    let file = BufReader::new(
        File::open(file).expect("couldn't open file")
    );


    // -- the following structs will hold the collected data from the image --

    let start_time = ::std::time::Instant::now();


    // -- read the file, summing up the average pixel values --

    // start reading the file, extracting the meta data of the image
    let reader = exr::block::read(file, true).unwrap();

    // print progress only if it advances more than 1%
    let mut current_progress_percentage = 0;

    // create the empty data structure that will collect the analyzed results,
    // based on the extracted meta data of the file
    let mut layers = reader.headers().iter()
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
            let layer = &mut layers[line.location.layer];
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

    return layers;
}