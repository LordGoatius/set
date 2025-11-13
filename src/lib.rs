pub mod attrs;
pub mod card;
pub mod player;
use attrs::*;
use card::*;
use player::*;

fn deck() -> Vec<Card> {
    use Color::*;
    use Number::*;
    use Shading::*;
    use Shape::*;

    let mut vec = Vec::with_capacity(81);
    for num in [One, Two, Three] {
        for color in [Red, Blue, Green] {
            for shape in [Diamond, Squiggle, Pill] {
                for shade in [Full, Partial, None] {
                    vec.push(Card {
                        num,
                        color,
                        shape,
                        shade,
                    });
                }
            }
        }
    }
    vec
}

struct Game {
    deck: Vec<Card>,
    table: Vec<Card>,
    players: Vec<Player>,
}

impl Game {
    
}

#[cfg(test)]
pub mod test {
    use crate::deck;
    use crate::{attrs, Card};
    use attrs::Color::*;
    use attrs::Number::*;
    use attrs::Shading::*;
    use attrs::Shape::*;

    #[test]
    fn testing() {
        let card0 = Card {
            num: Three,
            color: Blue,
            shape: Diamond,
            shade: Full,
        };

        let card1 = Card {
            num: Two,
            color: Red,
            shape: Squiggle,
            shade: Partial,
        };

        let card2 = Card::find_set([card0, card1]);
        println!("{card2:?}");
    }

    #[test]
    fn test_all_sets() {
        use itertools::iproduct;

        let deck = deck();
        for (i, j) in iproduct!(deck.clone(), deck.clone()) {
            let set_card = Card::find_set([i, j]);
            assert!(deck.contains(&set_card));
            assert!(Card::is_set([i, j, set_card]));
        }
    }
}
