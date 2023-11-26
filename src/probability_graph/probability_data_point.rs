use crate::probability_graph::probability::Probability;

#[derive(Debug)]
pub struct ProbabilityDataPoint {
    number_of_successes: u32,
    probability: Probability
}

impl Default for ProbabilityDataPoint {
    fn default() -> Self {
        ProbabilityDataPoint::new()
    }
}

impl Clone for ProbabilityDataPoint {
    fn clone(&self) -> Self {
        ProbabilityDataPoint {
            number_of_successes: self.number_of_successes,
            probability: self.probability.clone()
        }
    }
}

impl ProbabilityDataPoint {
    pub fn new() -> Self {
        ProbabilityDataPoint {
            number_of_successes: 0,
            probability: Probability::default()
        }
    }

    pub fn number_of_successes(self: &Self) -> u32 {
        self.number_of_successes
    }

    pub fn probability(self: &Self) -> &Probability { &self.probability }

    pub fn and_merge(self: &Self, probability: &Probability, success: bool) -> ProbabilityDataPoint {
        let new_number_of_successes = if success { self.number_of_successes + 1 } else { self.number_of_successes };
        let new_probability = self.probability.and(probability);
        ProbabilityDataPoint {
            number_of_successes: new_number_of_successes,
            probability: new_probability.reduce_fraction()
        }
    }

    pub fn or_merge(self: &Self, probability_data_point: &ProbabilityDataPoint) -> ProbabilityDataPoint {
        let new_probability = self.probability.or(&probability_data_point.probability);
        ProbabilityDataPoint {
            number_of_successes: self.number_of_successes,
            probability: new_probability.reduce_fraction()
        }
    }
}