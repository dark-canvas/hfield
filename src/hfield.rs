use sdl2::rect::Point;

use crate::{pcx::Pcx, WIN_HEIGHT};

static PERSPECTIVE_NEAR_WIDTH : f64 = 100.0;
static DEPTH: f64 = 500.0;
// Anyting < 10 appears roughly the same
static MIN_DEPTH: f64 = 2.0;
static SLOPE: f64 = 1.0;

static BORDER: f64 = 90.0;                   /* should be DEPTH+(DEPTH/2) */

// this is, effectively, where you wan the horizon to be...
static BASELINE: i16 = (crate::WIN_HEIGHT/2) as i16;
static PLAYER_HEIGHT: f64 = 100.0;

// TODO: roll this into the emap data itself, rather that statically adjust the 
// values at runtime
static SCALE:f64 = 1.0; //crate::WIN_HEIGHT as f64/256.0;

pub struct HField {
    hmap: Vec<u16>,
    cmap: Vec<Colour>,
    map_width: usize,
    map_height: usize,
    sine: [f64; 360],
    cosine: [f64; 360],
    view_offsets: [ViewOffsets; 360],
    angle: u16,
    speed: f64,
    //current_view: View,
    pos: PointF64,
}

#[derive(Copy)]
#[derive(Clone)]
struct PointF64 {
    x: f64,
    y: f64,
}

struct View {
    left: PointF64,
    right: PointF64,
    centre: PointF64,
}

// These are looked up, based on the angle the player is looking, and translated 
// into position based on the players current position on the map
#[derive(Copy)]
#[derive(Clone)]
struct ViewOffsets {
    far_left: PointF64,
    far_right: PointF64,
    near_left: PointF64,
    near_right: PointF64,
}

impl ViewOffsets {
    fn new() -> ViewOffsets {
        ViewOffsets {
            far_left: PointF64 { x: 0.0, y: 0.0 },
            far_right: PointF64 { x: 0.0, y: 0.0 },
            near_left: PointF64 { x: 0.0, y: 0.0 },
            near_right: PointF64 { x: 0.0, y: 0.0 },
        }
    }
}

pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

struct ElevationPoint {
    height: i16,
    r: u8,
    g: u8,
    b: u8,
}

impl HField {
    pub fn turn_left(&mut self) {
        if self.angle > 0 {
            self.angle -= 1;
        } else {
            self.angle = 359;
        }
    }

    pub fn turn_right(&mut self) {
        if self.angle < (360-1) {
            self.angle += 1
        } else {
            self.angle = 0
        }
    }

    pub fn speed_up(&mut self) {
        self.speed = 1.0;
    }

    pub fn stop(&mut self) {
        self.speed = 0.0;
    }

    pub fn render(&mut self, buffer: &mut [u8], width: usize, height: usize, bytes_per_line: usize) {
        let mut buf1 : Vec<ElevationPoint> = Vec::with_capacity(width);
        let mut buf2 : Vec<ElevationPoint> = Vec::with_capacity(width);
        let mut tbuf = &mut buf1;
        let mut bbuf = &mut buf2;

        let look_at: usize = self.angle as usize;

        self.pos.x += (self.speed*self.sine[look_at]);
        self.pos.y += (self.speed*self.cosine[look_at]);

        /* check if the player is in bounds: TODO make this better */
        /* NOTE: 256.0 is the width and height of the default heightmaps */
        if self.pos.x < BORDER {
            self.pos.x = BORDER
        }
        if self.pos.x > self.map_width as f64 - BORDER {
            self.pos.x = self.map_width as f64 - BORDER
        }
        if self.pos.y < BORDER {
            self.pos.y = BORDER
        }
        if self.pos.y > self.map_height as f64 - BORDER {
            self.pos.y = self.map_height as f64 - BORDER
        }

        // calculate the current view based on our view-offsets, which are pre-calculated based 
        // on the angle the player is looking, and are offsets from their current position
        let current_view : View  = View {
            centre: self.pos,
            left: PointF64 { 
                x: (self.view_offsets[look_at].far_left.x + self.pos.x), 
                y: (self.view_offsets[look_at].far_left.y + self.pos.y),
            },
            right: PointF64 { 
                x: (self.view_offsets[look_at].far_right.x + self.pos.x), 
                y: (self.view_offsets[look_at].far_right.y + self.pos.y), 
            }
        };

        /* first we calculate our triangle traversing steps.  What these numbers
           represent is what you add to the current x and y to get one step closer 
           to the viewer (ie: step up one rendering line) */
        let tx1_step = (current_view.centre.x - current_view.left.x) / DEPTH;
        let ty1_step = (current_view.centre.y - current_view.left.y) / DEPTH;
        let tx2_step = (current_view.centre.x - current_view.right.x) / DEPTH;
        let ty2_step = (current_view.centre.y - current_view.right.y) / DEPTH;
   
        let mut tx1 = current_view.left.x;
        let mut ty1 = current_view.left.y;
        let mut tx2 = current_view.right.x; 
        let mut ty2 = current_view.right.y;
   
        let mut hx_step = (tx2-tx1)/(width as f64);
        let mut hy_step = (ty2-ty1)/(width as f64);
   
        let mut hx = tx1;
        let mut hy = ty1;
        let mut depth = DEPTH+1.0;

        // TODO: this isn't bytes per line anymore... it's just a width... remove it...
        let map_bytes_per_line = self.map_width;

        /* take the viewers height based on what their standing on, and add 50,
           this effectly makes the user's height 50 */
        let player_height = self.hmap[(current_view.centre.y as usize) * map_bytes_per_line + (current_view.centre.x as usize)] as f64 + PLAYER_HEIGHT;

        // do the first line
        // TODO: figure out best perspective
        let mut per = 60.0 / depth;
        for c in 0..width {
            let pos = (hy as usize)*map_bytes_per_line+(hx as usize);
            let colour = &self.cmap[pos];
            let edata = ElevationPoint { 
                height: BASELINE - ((self.hmap[pos] as f64 * SCALE - player_height) * per) as i16,  // TODO: make hmap all f64 and scaled to fit screen res?
                r: (colour.r), 
                g: (colour.g), 
                b: (colour.b) };
            tbuf.push(edata);
            // to expand out the other vector...
            bbuf.push(ElevationPoint { height: (0), r: (0), g: (0), b: (0) });
            hx+=hx_step;
            hy+=hy_step;
        }
        tx1 += tx1_step;   // increase left side
        ty1 += ty1_step;
        tx2 += tx2_step;   // increase right side
        ty2 += ty2_step;
        depth -= 1.0;
        self.draw_sky(buffer, width, bytes_per_line, tbuf);

        // do the intermediate lines
        // TODO: starting value is technically different from the C version:
        //       for(i = DEPTH-1; i > 2; i--) {
        //       But I think this is, possibly, more correct?
        for _ in ((MIN_DEPTH as usize)..(depth as usize)).rev().step_by(1) {
            hx_step = (tx2-tx1)/width as f64;
            hy_step = (ty2-ty1)/width as f64;
            hx = tx1; hy = ty1;
            per = 60.0 / depth;
            for c in 0..width {
                let pos = (hy as usize)*map_bytes_per_line+(hx as usize);
                let colour = &self.cmap[pos];

                bbuf[c] = ElevationPoint { 
                    height: BASELINE - ((self.hmap[pos] as f64 * SCALE - player_height) * per) as i16,
                    r: (colour.r), 
                    g: (colour.g), 
                    b: (colour.b) };
                hx+=hx_step;
                hy+=hy_step;
            }
            tx1 += tx1_step;    // increase left side
            ty1 += ty1_step;
            tx2 += tx2_step;    // increase right side
            ty2 += ty2_step;
            self.vertical_lines(buffer, width, height, bytes_per_line, tbuf, bbuf);
            depth -= 1.0;

            // swap the top and bottom buffer (bottom becomes top, and we'll loop again to fill in the bottom)
            let mut temp = tbuf;
            tbuf = bbuf;
            bbuf = temp;
        }
        
        // do the last line
        hx_step = (tx2-tx1)/width as f64;
        hy_step = (ty2-ty1)/width as f64;
        hx = tx1; hy = ty1;
        for c in 0..width {
            // vertical_lines usese tbuf for the colour, so technically this section doesn't 
            // even need to calculate `pos` or `colour`... although if vertical_lines is eventually 
            // updated to perform some colour interpolation between endpoints, then it's best to just 
            // provide it anyway... 
            let pos = (hy as usize)*map_bytes_per_line+(hx as usize);
            let colour = &self.cmap[pos];
            bbuf[c] = ElevationPoint { 
                height: (crate::WIN_HEIGHT-1) as i16,
                r: (colour.r), 
                g: (colour.g), 
                b: (colour.b) };
            hx+=hx_step;
            hy+=hy_step;
        }
        self.vertical_lines(buffer, width, height, bytes_per_line, tbuf, bbuf);
    }

    fn draw_sky(&self, buffer: &mut [u8], width: usize, bytes_per_line: usize, ebuf: &Vec<ElevationPoint>) {
        for x in (0..ebuf.len()) {
            if ebuf[x].height > 0 {
                let length = if ebuf[x].height < (crate::WIN_HEIGHT-1) as i16 { ebuf[x].height } else { (crate::WIN_HEIGHT-1) as i16 };
                let mut pos = x * 3;
                for i in 0..length {
                    buffer[pos] = 0;
                    buffer[pos+1] = 0;
                    buffer[pos+2] = 0;
                    pos += bytes_per_line;
                }
            }
        }
    }

    fn clamp(num: i16, min: i16, max: i16) -> i16 {
        if num < min {
            return min;
        } else if num > max {
            return max;
        }
        return num;
    }

    fn vertical_lines(&self, buffer: &mut [u8], width: usize, height: usize, bytes_per_line: usize,
                            tbuf: &Vec<ElevationPoint>, bbuf: &Vec<ElevationPoint>) {
        for x in (0..tbuf.len()) {
            if bbuf[x].height > tbuf[x].height {
                // TODO: make these a macro?
                let theight = Self::clamp(tbuf[x].height, 0, (crate::WIN_HEIGHT-1) as i16);
                let bheight = Self::clamp(bbuf[x].height, 0, (crate::WIN_HEIGHT-1) as i16);
 
                let length = bheight - theight;
                let mut pos = theight as usize * bytes_per_line + (x * 3);
                for i in 0..length {
                    buffer[pos] = tbuf[x].r;
                    buffer[pos+1] = tbuf[x].g;
                    buffer[pos+2] = tbuf[x].b;
                    pos += bytes_per_line;
                }
            }
        }
    }

    pub fn new_from_pcx(hmap: &str, cmap: &str) -> HField {
        let cmap_pcx = Pcx::new(cmap);
        let hmap_pcx = Pcx::new(hmap);

        let palette = cmap_pcx.get_palette();
        let cmap: Vec<Colour> = cmap_pcx.get_image().iter().map( |colour_index: &u8| { 
            Colour{
                r: palette[*colour_index as usize].r,
                g: palette[*colour_index as usize].g,
                b: palette[*colour_index as usize].b,
            }
        } ).collect();

        // scale up a vector of u8 data types into u16...
        //let hmap: Vec<u16> = hmap_pcx.get_image().iter().map(|height: &u8| { (*height as u16)*256} ).collect();
        let hmap: Vec<u16> = hmap_pcx.get_image().iter().map(|height: &u8| { *height as u16} ).collect();

        Self::new(hmap, cmap, hmap_pcx.get_header().h_res as usize, hmap_pcx.get_header().v_res as usize)
    }

    pub fn new(hmap: Vec<u16>, cmap: Vec<Colour>, width: usize, height: usize) -> HField {
        let mut sine: [f64; 360] = [0.0; 360];
        let mut cosine: [f64; 360] = [0.0; 360];
        let mut view_offsets: [ViewOffsets; 360] = [ViewOffsets::new(); 360];

        for i in 0..360 {
            let angle_radians = (i as f64) * std::f64::consts::PI / 180.0;
            sine[i]   = angle_radians.sin();
            cosine[i] = angle_radians.cos();

            let lefty  = (DEPTH * cosine[i]) +
                (SLOPE * DEPTH * sine[i]);

            let leftx  = (DEPTH * sine[i]) -
                (SLOPE * DEPTH * cosine[i]);

            let righty = (DEPTH * cosine[i]) -
                (SLOPE * DEPTH * sine[i]);

            let rightx = (DEPTH * sine[i]) +
                (SLOPE * DEPTH * cosine[i]);

            view_offsets[i].far_left.y = lefty;
            view_offsets[i].far_left.x = leftx;
            view_offsets[i].far_right.x = rightx;
            view_offsets[i].far_right.y = righty;

            // TODO: determine near_left and near_right, which are offsets "beside" the player's 
            // point on the map (i.e., 90 degrees from the direction they're looking) and are used to 
            // widen the FOV directly in front of the player (i.e., instead of rendering a single point 
            // of map data in front of the user, render a band of data)
            let perpendicular_to_i = (i+90)%360;
            let half_near_width = PERSPECTIVE_NEAR_WIDTH / 2.0;
            view_offsets[i].near_left.x = (-half_near_width)*sine[perpendicular_to_i];
            view_offsets[i].near_left.y = (-half_near_width)*cosine[perpendicular_to_i];
            view_offsets[i].near_right.x = half_near_width*sine[perpendicular_to_i];
            view_offsets[i].near_right.y = half_near_width*cosine[perpendicular_to_i];
        }

        let player_pos = PointF64{ 
            x: (width / 2) as f64, 
            y: (height / 2) as f64
        };
 
        HField {
            cmap : cmap,
            hmap : hmap,
            map_width: width,
            map_height: height,
            view_offsets: view_offsets,
            sine: sine,
            cosine: cosine,
            angle: 0,
            speed: 0.0,
            pos: player_pos,
        } 
    }
}