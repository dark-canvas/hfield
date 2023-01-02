use crate::pcx::Pcx;

static DEPTH: f64 = 60.0;
static SLOPE: f64 = 1.0;

pub struct HField {
    hmap: Pcx,
    cmap: Pcx,
    sine: [f64; 360],
    cosine: [f64; 360],
    leftx: [f64; 360],
    lefty: [f64; 360],
    rightx: [f64; 360],
    righty: [f64; 360],
    angle: u16,
    direction: u16,
    speed: u16,

}

impl HField {
    pub fn render(&self, buffer: &mut [u8], width: usize, height: usize, bytes_per_line: usize) {
        for y in 0..256 {
            for x in 0..256 {
                let offset = y * bytes_per_line + x * 3;
                buffer[offset] = x as u8;
                buffer[offset + 1] = y as u8;
                buffer[offset + 2] = 0;
            }
        }
    }

    pub fn new(hmap: &str, cmap: &str) -> HField {
        let mut sine: [f64; 360] = [0.0; 360];
        let mut cosine: [f64; 360] = [0.0; 360];
        let mut leftx: [f64; 360] = [0.0; 360];
        let mut lefty: [f64; 360] = [0.0; 360];
        let mut rightx: [f64; 360] = [0.0; 360];
        let mut righty: [f64; 360] = [0.0; 360];

        for i in 0..360 {
            let angle_radians = (i as f64) * std::f64::consts::PI / 180.0;
            sine[i]   = angle_radians.sin();
            cosine[i] = angle_radians.cos();

            lefty[i]  = (DEPTH * cosine[i]) +
                (SLOPE * DEPTH * sine[i]);

            leftx[i]  = (DEPTH * sine[i]) -
                (SLOPE * DEPTH * cosine[i]);

            righty[i] = (DEPTH * cosine[i]) -
                (SLOPE * DEPTH * sine[i]);

            rightx[i] = (DEPTH * sine[i]) +
                (SLOPE * DEPTH * cosine[i]);
        }

        HField {
            cmap : Pcx::new(cmap),
            hmap : Pcx::new(hmap),
            leftx: leftx,
            lefty: lefty,
            rightx: rightx,
            righty: righty,
            sine: sine,
            cosine: cosine,
            angle: 0,
            direction: 0,
            speed: 0,
        }   
    }
}