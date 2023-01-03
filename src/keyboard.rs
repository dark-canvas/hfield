pub struct Keyboard {
    key_state: [bool; 256],
}

impl Keyboard {

    pub fn set_key_state(&mut self, scan_code: usize, value: bool) {
        if scan_code < 255 {
            self.key_state[scan_code] = value
        } else {
            println!("Key {} too large for key array", scan_code)
        }
        //println!("{:?}", key_state);
    }

    pub fn key_down(&mut self, scan_code: usize) {
        self.set_key_state(scan_code, true);
    }

    pub fn key_up(&mut self, scan_code: usize) {
        self.set_key_state(scan_code, false);
    }

    pub fn is_key_pressed(&self, scan_code: usize) -> bool {
        return self.key_state[scan_code];
    }

    pub fn new() -> Keyboard {
        Keyboard {
            key_state: [false; 256],
        }
    }
}