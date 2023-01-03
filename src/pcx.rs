use std::mem::{size_of, transmute};
use std::fs::File;
use std::io::prelude::*;
use std::io::SeekFrom;

/* PCX FILE HEADER STRUCTURE */

#[derive(Debug)]
#[repr(C)]
pub struct PcxHeader  {
    pub id: u8,                      /* manufacturer's id (always 0xa0)  */
    pub ver: u8,                     /* PCX version                      */
    pub encoding: u8,                /* compression method (always 1)    */
    pub bits_per_pixel: u8,            /* the # of bits per pixel          */
    pub x_min: u16,
    pub y_min: u16,              /* image start                      */
    pub x_max: u16,
    pub y_max: u16,              /* image size                       */
    pub h_res: u16,                   /* horizontal resolution            */
    pub v_res: u16,                   /* vertical reoslution              */
    pub palette16: [u8; 48],           /* 16 color pallette               
                                      (not used with 256 color)        */
    reserved: u8,                /* not used                         */
    pub color_planes: u8,             /* # of color planes                */
    pub bytes_per_line: u16,          /* # of bytes per line              */
    pub palette_type: u16,            /* pallete type (grey or color)     */
    filler: [u8; 58],              /* not used                         */
}

#[derive(Copy)]
#[derive(Clone)]
pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8
}


impl Colour {
    fn new() -> Colour {
        Colour {r: 0, g: 0, b: 0}
    }
}

pub struct Pcx {
    header: PcxHeader,
    image: Vec<u8>,
    palette: [Colour; 256]
}


impl Pcx {
    fn read_header(file: &mut File) -> PcxHeader {
        let mut h = [0u8; size_of::<PcxHeader>()];
    
        file.read_exact(&mut h[..]).unwrap();
    
        unsafe { transmute(h) }
    }

    fn read_image(file: &mut File, header: &PcxHeader) -> Vec<u8> {
        file.seek(SeekFrom::Start(size_of::<PcxHeader>().try_into().unwrap())).unwrap();

        let width = header.x_max - header.x_min;
        let height = header.y_max - header.y_min;
        let image_size = width * height;
    
        let mut image: Vec<u8> = Vec::new();
        let mut count: u8 = 0;
        let mut byte: u8 = 0;
        for _ in 0..image_size {
            if count == 0 {
                byte = read_byte(&mut *file);
                if byte > 0xbf {
                    count = byte & 0x3f;
                    byte = read_byte(&mut *file);
                } else {
                    count = 1
                }
            }
            count -= 1;
            image.push(byte);
        }
        return image;
    }

    fn read_palette(file: &mut File) -> [Colour; 256] {
        let mut palette = [Colour::new(); 256];
        file.seek(SeekFrom::End(-768)).unwrap();
        for i in 0..256 {
            palette[i].r = read_byte(&mut *file);
            palette[i].g = read_byte(&mut *file);
            palette[i].b = read_byte(&mut *file);
        }
        return palette;
    }

    pub fn get_header(&self) -> &PcxHeader {
        return &self.header
    }

    pub fn get_image(&self) -> &Vec<u8> {
        return &self.image;
    }

    pub fn get_palette(&self) -> &[Colour; 256] {
        return &self.palette;
    }

    pub fn new(filename: &str) -> Pcx {
        let mut file = File::open(filename).unwrap();

        let header= Self::read_header(&mut file);
        let image = Self::read_image(&mut file, &header);

        Pcx {
            header: header,
            image: image,
            palette: Self::read_palette(&mut file)
        }
    }
}

// We expect to be able to read the build, so opt for the simple API and allow any 
// errors to crash the program...
fn read_byte<R: Read>(reader: R) -> u8 {
    match reader.bytes().next() {
        Some(result) => result.unwrap(),
        None => panic!("Couldn't read byte"),
    }
}