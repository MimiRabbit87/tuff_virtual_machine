pub const COLOR_BLACK: u32 = 0x000000;
pub const COLOR_WHITE: u32 = 0xFFFFFF;

pub struct Screen {
    buffer: [u32; 64 * 32],
}

impl Screen {
    pub fn new() -> Self {
        Screen {
            buffer: [0; 64 * 32],
        }
    }

    #[inline(always)]
    pub fn get_buffer(self: &Self) -> &[u32; 64 * 32] {
        &self.buffer
    }

    pub fn draw_sprite(self: &mut Self, x: usize, y: usize, sprite: &[u8]) -> bool {
        let x_start: usize = x % 64;
        let y_start: usize = y % 32;

        let mut collision: bool = false;
        for (row, &byte) in sprite.iter().enumerate() {
            let y_position: usize = y_start + row;
            if y_position >= 32 {
                break;
            };
            for column in 0..8 {
                let x_position: usize = x_start + column;
                if x_position >= 64 {
                    break;
                };
                if (byte >> (7 - column)) & 1 == 1 {
                    if self.xor_pixel(x_position, y_position, COLOR_WHITE) {
                        collision = true;
                    };
                };
            }
        }
        collision
    }

    #[inline(always)]
    pub fn clear(self: &mut Self) -> () {
        self.buffer = [0; 64 * 32];
    }

    #[inline(always)]
    fn xor_pixel(self: &mut Self, x_position: usize, y_position: usize, set: u32) -> bool {
        let index: usize = y_position * 64 + x_position;
        let old: u32 = self.buffer[index];
        self.buffer[index] = old ^ set;
        old != COLOR_BLACK && set != COLOR_BLACK
    }
}
