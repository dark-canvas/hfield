use std::vec;

pub struct SineCosineTable {
    sine: Vec<f64>,
    cosine: Vec<f64>,
}

impl SineCosineTable {
    pub fn get_resolution(&self) -> usize {
        self.sine.len()
    }

    pub fn get_index(&self, angle: f64) -> usize {
        (angle * self.sine.len() as f64 / 360.0) as usize
    }

    pub fn sine(&self, angle: f64) -> f64 {
        self.sine[ self.get_index(angle) ]
    }

    pub fn cosine(&self, angle: f64) -> f64 {
        self.cosine[ self.get_index(angle) ]
    }

    pub fn sine_si(&self, scaled_index: usize) -> f64 {
        self.sine[ scaled_index ]
    }

    pub fn cosine_si(&self, scaled_index: usize) -> f64 {
        self.cosine[ scaled_index ]
    }

    pub fn new(resolution: usize) -> SineCosineTable {

        let mut result = SineCosineTable{
            sine: Vec::new(),
            cosine: Vec::new(),
        };

        for i in 0..resolution {
            let scaled_angle = ((i as f64) * 360.0 / resolution as f64);
            let angle_radians = scaled_angle * std::f64::consts::PI / 180.0;
            result.sine.push(angle_radians.sin());
            result.cosine.push(angle_radians.cos());
        }

        return result;
    }
}