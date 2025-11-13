#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    One   = 0b001,
    Two   = 0b010,
    Three = 0b100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red   = 0b001,
    Blue  = 0b010,
    Green = 0b100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Diamond  = 0b001,
    Squiggle = 0b010,
    Pill     = 0b100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shading {
    Full    = 0b001,
    Partial = 0b010,
    None    = 0b100,
}

impl Number {
    pub fn find_set(numbers: [Number; 2]) -> Number {
        if numbers[0] == numbers[1] {
            numbers[0]
        } else {
            unsafe {
                std::mem::transmute(
                    0b111 & !(numbers[0] as u8) & !(numbers[1] as u8)
                )
            }
        }
    }
}

impl Shape {
    pub fn find_set(shapes: [Shape; 2]) -> Shape {
        if shapes[0] == shapes[1] {
            shapes[0]
        } else {
            unsafe {
                std::mem::transmute(
                    0b111 & !(shapes[0] as u8) & !(shapes[1] as u8)
                )
            }
        }
    }
}

impl Color {
    pub fn find_set(colors: [Color; 2]) -> Color {
        if colors[0] == colors[1] {
            colors[0]
        } else {
            unsafe {
                std::mem::transmute(
                    0b111 & !(colors[0] as u8) & !(colors[1] as u8)
                )
            }
        }
    }
}

impl Shading {
    pub fn find_set(shadings: [Shading; 2]) -> Shading {
        if shadings[0] == shadings[1] {
            shadings[0]
        } else {
            unsafe {
                std::mem::transmute(
                    0b111 & !(shadings[0] as u8) & !(shadings[1] as u8)
                )
            }
        }
    }
}

