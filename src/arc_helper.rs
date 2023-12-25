// TODO: move thtis out of hfield and into its own location...
use crate::hfield::CircleOffsets;

pub struct ArcHelper<'a> {
    circle: &'a Box<CircleOffsets>,
    increment: f64,
    ideal_index: f64,
    actual_index: usize,
    max_index: usize,
}

impl<'a> ArcHelper<'a> {

    pub fn increment(&mut self, x: &mut f64, y: &mut f64) {
        self.ideal_index += self.increment;
        if self.ideal_index >= self.max_index as f64 {
            self.ideal_index -= self.max_index as f64
        }
        while self.actual_index != self.ideal_index as usize {
            *x += self.circle.offsets[self.actual_index].x_offset;
            *y += self.circle.offsets[self.actual_index].y_offset;
            self.actual_index += 1;
            if self.actual_index >= self.max_index {
                self.actual_index -= self.max_index;
            }
        }
    }

    pub fn new(circle: &'a Box<CircleOffsets>, start_angle: usize, end_angle: usize, width: usize) -> ArcHelper<'a> {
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

        ArcHelper {
            circle: circle,
            increment: circle_increment,
            ideal_index: start_index as f64,
            actual_index: start_index,
            max_index: max_index,
        }
    }
}