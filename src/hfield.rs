// TOOD: Some approximation of a rounded cone for perspective?
//       Currently we interpolate between the far left and far right points, in a line, but 
//       that means that objects directly in front of us have a less deep field of view.
//       Put another way, when we turn away from an invisible object, it may end up becoming 
//       visible in our peripheral vision.

use sdl2::sys::SDL_HINT_RENDER_LOGICAL_SIZE_MODE;

use crate::{pcx::Pcx, WIN_HEIGHT, sine_cosine_table::SineCosineTable};
use std::vec;

// A "look_at" angle of 0 is pointing down to the bottom of the screen.
// Left subtracts from angle
// Right adds to angle
//
//             180
//              |
//              |
//              |
//  360 --------+-------- 90
//              |
//              |
//              |
//              0

// number of data points to use closer to viewer; results in more detail up close, but 
// currently results in a warped perspective when moving (everything ends up getting a 
// "sucked down" look at is nears the camera)
// When continually rotating,I think the reason for this becomes more visible... the rotation, near 
// the player, no longer appears to be circular, but rather oval-like.
// In reality, something directly in front of you disappears when you turn your head, but 
// with this widening of the data near the player, it doesn't actually disappear; it's still 
// squished into the screen at the edge for longer than you'd expect, and it makes the 
// rotation seem unnatural; almost a bit of a fish-eye distortion near the player.
static PERSPECTIVE_NEAR_WIDTH : f64 = 0.0;
const DEPTH: f64 = 256.0;
const FOV: usize = 60;
const HALF_FOV: usize = FOV/2;
// Anyting < 10 appears roughly the same
static MIN_DEPTH: f64 = 2.0;
static DEPTH_SKEW: f64 = 0.0;

static BORDER: f64 = DEPTH + (DEPTH/2.0);                   /* should be DEPTH+(DEPTH/2) */

// this is, effectively, where you wan the horizon to be...
static BASELINE: i16 = 100 as i16;
static PLAYER_HEIGHT: f64 = 500.0;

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
    sine_cosine_table: SineCosineTable,
    // had to made this a box, otherwise ran ou of a stack space...
    circle_offsets: [Box<CircleOffsets>; DEPTH as usize],
    view_offsets: [ViewOffsets; 360],
    angle: u16,
    speed: f64,
    pos: PointF64,
}

#[derive(Copy)]
#[derive(Clone)]
struct PointF64 {
    x: f64,
    y: f64,
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(Debug)]
struct Offset64 {
    x_offset: f64,
    y_offset: f64,
}

impl Offset64 {
    pub fn new() -> Offset64 {
        Offset64 {
            x_offset: 0.0,
            y_offset: 0.0,
        }
    }

    pub fn make(x: f64, y: f64) -> Offset64 {
        Offset64 {
            x_offset: x,
            y_offset: y,
        }
    }
}

//#[derive(Copy)]
#[derive(Clone)]
struct CircleOffsets {
    degree_index: [u32; 360],
    offsets: Vec<Offset64>,
}

impl CircleOffsets {
    pub fn new() -> CircleOffsets {
        CircleOffsets {
            degree_index: [0; 360],
            offsets: Vec::new()
        }
    }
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

    fn translate(&self, pos: PointF64) -> ViewOffsets {
        ViewOffsets {
            far_left: PointF64 { 
                x: (self.far_left.x + self.near_left.x + pos.x), 
                y: (self.far_left.y + self.near_left.y + pos.y),
            },
            far_right: PointF64 { 
                x: (self.far_right.x + self.near_right.x + pos.x), 
                y: (self.far_right.y + self.near_right.y + pos.y), 
            },
            near_left: PointF64 { 
                x: (self.near_left.x + pos.x), 
                y: (self.near_left.y + pos.y),
            },
            near_right: PointF64 { 
                x: (self.near_right.x + pos.x), 
                y: (self.near_right.y + pos.y), 
            },
 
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
        let current_view = self.view_offsets[look_at].translate(self.pos);

        /* first we calculate our triangle traversing steps.  What these numbers
           represent is what you add to the current x and y to get one step closer 
           to the viewer (ie: step up one rendering line) */
        let tx1_step = (current_view.near_left.x - current_view.far_left.x) / DEPTH;
        let ty1_step = (current_view.near_left.y - current_view.far_left.y) / DEPTH;
        let tx2_step = (current_view.near_right.x - current_view.far_right.x) / DEPTH;
        let ty2_step = (current_view.near_right.y - current_view.far_right.y) / DEPTH;
   
        let mut tx1 = current_view.far_left.x;
        let mut ty1 = current_view.far_left.y;
        let mut tx2 = current_view.far_right.x; 
        let mut ty2 = current_view.far_right.y;
   
        let mut hx_step = (tx2-tx1)/(width as f64);
        let mut hy_step = (ty2-ty1)/(width as f64);
   
        let mut hx = tx1;
        let mut hy = ty1;
        let mut depth = DEPTH-1.0;
        

        // TODO: this isn't bytes per line anymore... it's just a width... remove it...
        let map_bytes_per_line = self.map_width;

        /* take the viewers height based on what their standing on, and add 50,
           this effectly makes the user's height 50 */
        let player_height = self.hmap[(self.pos.y as usize) * map_bytes_per_line + (self.pos.x as usize)] as f64 + PLAYER_HEIGHT;

        // TODO:
        // this iterates over the width of the screen, incrementing the height-field coordinates by a precalculated/constant delta.
        // In the new scenario, though, the increments are in the circle structs (one per depth), and are not linear.
        // So we either:
        //   - iterate over the circle offsets and relate those back to screen coordinates
        //      - means that if there are less circle offsets than screen pixels, we'll skip over many screen pixels and have to backfill
        //   - continue iterate over the width
        //      - will potentially need to iterate over multiple circle offsets per each screen pixel

        let mut start_angle: i64 = look_at as i64 - HALF_FOV as i64;
        if start_angle < 0 {
            start_angle += 360;
        }
        let mut end_angle = look_at as i64 + HALF_FOV as i64;
        if end_angle >= 360 {
            end_angle -= 360;
        }

        // TODO: there is a bunch of repetitive chunks of code for iterating these circle offsets, 
        // which can be refactored into a common helper class
        let circle = &self.circle_offsets[DEPTH as usize-1];

        let start_index = circle.degree_index[start_angle as usize] as usize;
        let end_index = circle.degree_index[end_angle as usize] as usize;
        let max_index = circle.offsets.len();
        let circle_length = if start_index > end_index {
            max_index - start_index + end_index
        } else {
            end_index - start_index
        };
        let circle_increment = circle_length as f64 / width as f64;
        let mut ideal_circle_index = start_index as f64;
        let mut circle_index = start_index;

        // do the first line
        // TODO: figure out best perspective
        let mut per = 60.0 / (depth + DEPTH_SKEW);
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

            ideal_circle_index += circle_increment;
            if ideal_circle_index >= max_index as f64 {
                ideal_circle_index -= max_index as f64
            }
            while circle_index != ideal_circle_index as usize {
                hx += circle.offsets[circle_index].x_offset;
                hy += circle.offsets[circle_index].y_offset;
                circle_index += 1;
                if circle_index >= max_index {
                    circle_index -= max_index;
                }
            }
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

            let circle = &self.circle_offsets[depth as usize];

            let start_index = circle.degree_index[start_angle as usize] as usize;
            let end_index = circle.degree_index[end_angle as usize] as usize;
            let max_index = circle.offsets.len();
            let circle_length = if start_index > end_index {
                max_index - start_index + end_index
            } else {
                end_index - start_index
            };
            let circle_increment = circle_length as f64 / width as f64;
            let mut ideal_circle_index = start_index as f64;
            let mut circle_index = start_index;
    
            hx = tx1; hy = ty1;
            per = 60.0 / (depth + DEPTH_SKEW);
            for c in 0..width {
                let pos = (hy as usize)*map_bytes_per_line+(hx as usize);
                let colour = &self.cmap[pos];

                bbuf[c] = ElevationPoint { 
                    height: BASELINE - ((self.hmap[pos] as f64 * SCALE - player_height) * per) as i16,
                    r: (colour.r), 
                    g: (colour.g), 
                    b: (colour.b) };

                ideal_circle_index += circle_increment;
                if ideal_circle_index >= max_index as f64 {
                    ideal_circle_index -= max_index as f64
                }
                while circle_index != ideal_circle_index as usize {
                    hx += circle.offsets[circle_index].x_offset;
                    hy += circle.offsets[circle_index].y_offset;
                    circle_index += 1;
                    if circle_index >= max_index {
                        circle_index -= max_index;
                    }
                }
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
        
        let circle = &self.circle_offsets[depth as usize];

        let start_index = circle.degree_index[start_angle as usize] as usize;
        let end_index = circle.degree_index[end_angle as usize] as usize;
        let max_index = circle.offsets.len();
        let circle_length = if start_index > end_index {
            max_index - start_index + end_index
        } else {
            end_index - start_index
        };
        let circle_increment = circle_length as f64 / width as f64;
        let mut ideal_circle_index = start_index as f64;
        let mut circle_index = start_index;

        // do the last line
        hx = tx1; hy = ty1;
        for c in 0..width {
            // vertical_lines usese tbuf for the colour, so technically this section doesn't 
            // even need to calculate `pos` or `colour`... although if vertical_lines is eventually 
            // updated to perform some colour interpolation between endpoints, then it's best to just 
            // provide it anyway... 
            let pos = (hy as usize)*map_bytes_per_line+(hx as usize);
            let colour = &self.cmap[pos];
            // TODO: remove tmp/debug override:
            //tbuf[c].r = 0;
            //tbuf[c].g = 0;
            //tbuf[c].b = 0;
            bbuf[c] = ElevationPoint { 
                height: (crate::WIN_HEIGHT-1) as i16,
                r: (colour.r), 
                g: (colour.g), 
                b: (colour.b) };

            ideal_circle_index += circle_increment;
            if ideal_circle_index >= max_index as f64 {
                ideal_circle_index -= max_index as f64
            }
            while circle_index != ideal_circle_index as usize {
                hx += circle.offsets[circle_index].x_offset;
                hy += circle.offsets[circle_index].y_offset;
                circle_index += 1;
                if circle_index >= max_index {
                    circle_index -= max_index;
                }
            }
        }
        self.vertical_lines(buffer, width, height, bytes_per_line, tbuf, bbuf);


        // after rendering, for debug details, let's display the view used (translated to 300,300)
        let view = self.view_offsets[look_at].translate( PointF64 { x: 300.0, y: 300.0 });
        let x_delta: i64 = self.pos.x as i64 - 300;
        let y_delta: i64 = self.pos.y as i64 - 300;

        let white : Colour = Colour{ r: 255, g: 255, b: 255 };
        self.pixel(buffer, width, height, bytes_per_line, &view.far_left, &white);
        self.pixel(buffer, width, height, bytes_per_line, &view.far_right, &white);
        self.pixel(buffer, width, height, bytes_per_line ,&view.near_left, &white);
        self.pixel(buffer, width, height, bytes_per_line, &view.near_right, &white);
        // test iterate the far side arch


        // JJW test the new projection model...

        tx1 = view.far_left.x;
        ty1 = view.far_left.y;
        tx2 = view.far_right.x; 
        ty2 = view.far_right.y;

        // TODO: figure out why I can't iterate down to 0 here...
        for depth in (0..(DEPTH as usize)).rev() {
            // draw a circle of radius 100, at (100,100) started at angle 270
            // need to actually iterate on these and get close the point...
            let mut x = tx1; //view.far_left.x;
            let mut y = ty1; //view.far_left.y;
            
            let red : Colour = Colour{ r: 255, g: 0, b: 0 };
            let circle = &self.circle_offsets[/*depth as usize*/depth];

            let mut start_angle: i64 = look_at as i64 - HALF_FOV as i64;
            if start_angle < 0 {
                start_angle += 360;
            }
            let mut end_angle = look_at as i64 + HALF_FOV as i64;
            if end_angle >= 360 {
                end_angle -= 360;
            }
            let start_index = circle.degree_index[start_angle as usize] as usize;
            let end_index = circle.degree_index[end_angle as usize] as usize;
            let max_index = circle.offsets.len();
            
            let mut fov_index = start_index;
            while fov_index != end_index {
                let offset_x = circle.offsets[fov_index].x_offset;
                let offset_y = circle.offsets[fov_index].y_offset;

                let next_x = x + offset_x;
                let next_y = y + offset_y;

                //println!("JJW x {} + x_offset {} = next_x {}", x, offset_x, next_x);
                //println!("JJW y {} + y_offset {} = next_y {}", y, offset_y, next_y);

                let point : PointF64  = PointF64 {
                    x: next_x,
                    y: next_y,
                };


                let map_x = x as i64 + x_delta;
                let map_y = y as i64 + y_delta;
                let pos = (map_y as usize)*map_bytes_per_line+(map_x as usize);
                let colour = &self.cmap[pos];

                self.pixel(buffer, width, height, bytes_per_line, &point, &colour);

                x = next_x;
                y = next_y;
                fov_index += 1;
                if fov_index >= max_index {
                    fov_index -= max_index;
                }
            }

            tx1 += tx1_step;   // increase left side
            ty1 += ty1_step;
            tx2 += tx2_step;   // increase right side
            ty2 += ty2_step;
        }
    }

    fn pixel(&self, buffer: &mut[u8], width: usize, height: usize, bytes_per_line: usize, point: &PointF64, colour: &Colour) {
        if (point.y as usize) < height && (point.x as usize) < width {
            let offset = point.y as usize * bytes_per_line + point.x as usize * 3;
            buffer[offset] = colour.r;
            buffer[offset+1] = colour.g;
            buffer[offset+2] = colour.b;
        }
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
        let sine_cosine_table = SineCosineTable::new(360*4);

        // TODO: remove this for the higher resolution sine_cosine_table above
        for i in 0..360 {
            let angle_radians = (i as f64) * std::f64::consts::PI / 180.0;
            sine[i]   = angle_radians.sin();
            cosine[i] = angle_radians.cos();
        }

        //let mut circle_offsets = [CircleOffsets; DEPTH as usize].map(|_| CircleOffsets::new());  // = [CircleOffsets::new(); DEPTH as usize];
        // JJW/TODO: also try out thte other method std::array::from
        // This creates a stack overflow
        //let mut circle_offsets = [(); DEPTH as usize].map(|_| CircleOffsets::new());
        // so does this... it may actually just be too big for the stack...
        let mut circle_offsets: [Box<CircleOffsets>; DEPTH as usize] = std::array::from_fn(|_| Box::new(CircleOffsets::new()));
        for radius in 1..DEPTH as usize {
            let resolution = sine_cosine_table.get_resolution();
            let last_index = resolution - 1;
            let mut last_x = (radius as f64*sine_cosine_table.sine_si(last_index));
            let mut last_y = (radius as f64*sine_cosine_table.cosine_si(last_index));

            for angle_index in 0..resolution {
                let angle = angle_index as f64 / 4.0;
                let angle_int = angle as usize;

                let x = (radius as f64*sine_cosine_table.sine_si(angle_index));
                let y = (radius as f64*sine_cosine_table.cosine_si(angle_index));

                circle_offsets[radius].offsets.push( Offset64::make(x - last_x, y - last_y));

                last_x = x;
                last_y = y;
            }

            for angle in 0..360 {
                circle_offsets[radius].degree_index[angle] = sine_cosine_table.get_index(angle as f64) as u32;
            }
        }

        // Debug...
        //for radius in 1..DEPTH as usize {
        //    println!("Radius {}:\n  {:?}", radius, circle_offsets[radius].offsets);
        //}

        // TODO: generate incremental offset circle data for circles with radious 0..DEPTH ?
        //       can this be rolled into the loop below?

        // D.x = x * cos(b) - y * sin(b)
        // D.y = y * cos(b) + x * sin(b)
        // Where:
        //   x == slope * depth
        //   y == depth
        // Therefore:
        //   A slope of 1 means x == y, therefore 45 * 2 == 90 degree FOV ??
        // Doing in this way means that depth is only consistent in the middle
        // The depth on the edges is greater
        // We want a consistent depth all around.
        for i in 0..360 {           
            let half_fov = (FOV / 2) as i64;
            let mut left_angle = i as i64 - half_fov;
            let mut right_angle = i as i64 + half_fov;
            if left_angle < 0 {
                left_angle += 360;
            }
            if right_angle >= 360 {
                right_angle -= 360;
            }

            // TODO: probably not a big deal, but based on the projection sample rendering, 
            // it looks like we're actually rendering the view backwards (what should be on 
            // the left according to the overhead projection, actually appears on the right)
            
            // This can obviouosly be reduced, due to the 0...
            let y = DEPTH;
            let x = 0.0;
            let lefty  = (y * cosine[left_angle as usize]) +
                (x * sine[i]);

            let leftx  = (y * sine[left_angle as usize]) -
                (x * cosine[i]);

            let righty = (y * cosine[right_angle as usize]) -
                (x * sine[i]);

            let rightx = (y * sine[right_angle as usize]) +
                (x * cosine[i]);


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
            sine_cosine_table: sine_cosine_table,
            circle_offsets: circle_offsets,
            angle: 0,
            speed: 0.0,
            pos: player_pos,
        }
    }
}