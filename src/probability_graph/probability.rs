use crate::Die;
use crate::probability_graph::math::gcd;

// Can be success or failure
#[derive(Debug)]
pub struct Probability {
    numerator: u32,
    denominator: u32
}

impl Default for Probability {
    fn default() -> Self {
        Probability { numerator: 1, denominator: 1 }
    }
}

impl Clone for Probability {
    fn clone(self: &Self) -> Self {
        Probability {
            numerator: self.numerator,
            denominator: self.denominator,
        }
    }
}

impl Probability {
    pub fn new(die: &Die, success: bool) -> Self {
        match success {
            true => {
                Probability { numerator: die.success_threshold, denominator: die.sides }
            }
            false => {
                Probability { numerator: die.sides - die.success_threshold, denominator: die.sides }
            }
        }
    }

    pub fn and(self: &Self, probability: &Probability) -> Probability {
        Probability {
            numerator: self.numerator * probability.numerator,
            denominator: self.denominator * probability.denominator
        }
    }

    pub fn or(self: &Self, probability: &Probability) -> Probability {
        let numerator = self.numerator * probability.denominator + probability.numerator * self.denominator;
        let denominator = self.denominator * probability.denominator;
        Probability {
            numerator,
            denominator
        }
    }

    pub fn reduce_fraction(mut self) -> Self {
        let gcd = gcd(self.numerator, self.denominator);
        self.numerator /= gcd;
        self.denominator /= gcd;
        self
    }

    pub fn to_percentage(&self) -> u32 {
        (self.numerator as f32 / self.denominator as f32 * 100.0) as u32
    }
}