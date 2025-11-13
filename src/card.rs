use std::fmt::Display;

use crate::attrs::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub num: Number,
    pub color: Color,
    pub shape: Shape,
    pub shade: Shading,
}

impl Card {
    pub fn is_set(cards: [Card; 3]) -> bool {
        let Card {
            num: num0,
            color: color0,
            shape: shape0,
            shade: shade0,
        } = cards[0];

        let Card {
            num: num1,
            color: color1,
            shape: shape1,
            shade: shade1,
        } = cards[1];

        let Card {
            num: num2,
            color: color2,
            shape: shape2,
            shade: shade2,
        } = cards[2];

        let nums = (num0 == num1 && num1 == num2) || (num0 != num1 && num1 != num2 && num2 != num0);
        let colors = (color0 == color1 && color1 == color2)
            || (color0 != color1 && color1 != color2 && color2 != color0);
        let shapes = (shape0 == shape1 && shape1 == shape2)
            || (shape0 != shape1 && shape1 != shape2 && shape2 != shape0);
        let shades = (shade0 == shade1 && shade1 == shade2)
            || (shade0 != shade1 && shade1 != shade2 && shade2 != shade0);

        nums && colors && shapes && shades
    }

    pub fn find_set(cards: [Card; 2]) -> Card {
        Card {
            num: Number::find_set([cards[0].num, cards[1].num]),
            color: Color::find_set([cards[0].color, cards[1].color]),
            shape: Shape::find_set([cards[0].shape, cards[1].shape]),
            shade: Shading::find_set([cards[0].shade, cards[1].shade]),
        }
    }
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Card { num, color, shape, shade } = self;
        let num = match num {
            Number::One => "One",
            Number::Two => "Two",
            Number::Three => "Three",
        };

        let color = match color {
            Color::Red => "red",
            Color::Blue => "blue",
            Color::Green => "green",
        };

        let shape = match shape {
            Shape::Diamond => "diamond",
            Shape::Squiggle => "squiggle",
            Shape::Pill => "pill",
        };

        let shade = match shade {
            Shading::Full => "fully",
            Shading::Partial => "partially",
            Shading::None => "not",
        };

        write!(f, "{num} {shade} shaded {color} {shape}")
    }
}
