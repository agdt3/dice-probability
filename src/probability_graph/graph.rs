use crate::probability_graph::probability_data_point::ProbabilityDataPoint;
use crate::probability_graph::{die::Die, probability::Probability};
use std::usize;

#[derive(Debug)]
pub struct Graph {
    probabilities: Vec<Probability>,
    probability_distribution: Vec<ProbabilityDataPoint>,
}

impl Graph {
    pub fn new(dice: &[Die]) -> Self {
        Graph {
            probabilities: Graph::build_probabilities_graph(dice),
            probability_distribution: vec![],
        }
    }

    pub fn len(self: &Self) -> usize {
        self.probabilities.len()
    }

    pub fn distribution(self: &Self) -> &Vec<ProbabilityDataPoint> {
        &self.probability_distribution
    }

    fn build_probabilities_graph(dice: &[Die]) -> Vec<Probability> {
        let length = Self::calculate_length(dice);
        // Root has probability 1, an identity probability
        let mut graph_vec = vec![Probability::default(); length];
        let mut last_indices: Vec<usize> = vec![0];
        for die in dice.iter() {
            let mut new_last_indices = vec![];
            for last_index in last_indices {
                let left_index = Graph::get_left_index(last_index);
                let right_index = Graph::get_right_index(last_index);
                graph_vec[left_index] = Probability::new(die, true);
                graph_vec[right_index] = Probability::new(die, false);
                new_last_indices.push(left_index);
                new_last_indices.push(right_index);
            }
            last_indices = new_last_indices
        }
        graph_vec
    }

    pub fn build_probabilities_distribution(self: &mut Self) {
        let mut probability_data_points = vec![ProbabilityDataPoint::default(); 0];
        Graph::traverse_and_accumulate(0, &self.probabilities, &ProbabilityDataPoint::default(), &mut probability_data_points);
        probability_data_points.sort_by(|a, b| a.number_of_successes().cmp(&b.number_of_successes()));
        self.probability_distribution = Graph::merge_probability_data_points(&probability_data_points);
    }

    fn traverse_and_accumulate(
        current_graph_index: usize,
        probabilities: &[Probability],
        current_probability_data_point: &ProbabilityDataPoint,
        data_points: &mut Vec<ProbabilityDataPoint>,
    ) {
        let left_index = Graph::get_left_index(current_graph_index);
        let right_index = Graph::get_right_index(current_graph_index);

        match (probabilities.get(left_index), probabilities.get(right_index)) {
            (Some(_), Some(_)) => {
                // Internal nodes, add up child probabilities
                let new_left_probability_data_point = current_probability_data_point
                    .and_merge(&probabilities[left_index], true);

                Graph::traverse_and_accumulate(
                    left_index,
                    probabilities,
                    &new_left_probability_data_point,
                    data_points
                );

                let new_right_probability_data_point = current_probability_data_point
                    .and_merge(&probabilities[right_index], false);

                Graph::traverse_and_accumulate(
                    right_index,
                    probabilities,
                    &new_right_probability_data_point,
                    data_points
                );
            }
            (None, None) => {
                // Leaf node, push results
                data_points.push(current_probability_data_point.clone());
            }
            (_, _) => {
                panic!("Either left or right branch empty, but not both!")
            }
        }
    }

    fn merge_probability_data_points(sorted_probability_data_points: &Vec<ProbabilityDataPoint>) -> Vec<ProbabilityDataPoint> {
        let mut merged_probability_data_points: Vec<ProbabilityDataPoint> = vec![];
        for data_point in sorted_probability_data_points.iter() {
            let last_merged_data_point = merged_probability_data_points.last();
            match last_merged_data_point {
                Some(last) => {
                    let last_merged_index = merged_probability_data_points.len() - 1;
                    if last.number_of_successes() == data_point.number_of_successes() {
                        let new_last_merged = data_point.or_merge(last);
                        merged_probability_data_points[last_merged_index] = new_last_merged;
                    }
                    else {
                        // New success data point
                        let reduced_data_point = data_point.clone(); //.reduce_probability();
                        merged_probability_data_points.push(reduced_data_point);
                    }
                }
                None => {
                    // Nothing in the merged vector, push
                    let reduced_data_point = data_point.clone(); //.reduce_probability();
                    merged_probability_data_points.push(reduced_data_point);
                }
            }
        }

        merged_probability_data_points
    }

    // Note: not really required for vectors, but still fun to know
    fn calculate_length(dice: &[Die]) -> usize {
        // 1 dice = 3 items (1 + 2)
        // 2 dice = 7 items (1 + 2 + 4)
        // 3 dice = 15 items (1 + 2 + 4 + 8)
        // 4 dice = 31 items (1 + 2 + 4 + 8 + 16)
        // ..
        // n(i) = n(i-1) * 2
        // 1 + 2^1 + 2^2 + 2^3... + 2^n
        // 1 + Sum (i=1 -> n) 2^i = 1 - 2(1 - 2^n)
        (1 - 2 * (1 - i32::pow(2, dice.len() as u32))) as usize
    }

    fn get_left_index(current_index: usize) -> usize {
        current_index * 2 + 1
    }

    fn get_right_index(current_index: usize) -> usize {
        current_index * 2 + 2
    }

    pub fn number_of_levels(self: &Self) -> u32 {
        // Max number of nodes (m) for level (n) = 2^(n+1) - 1
        // m = 2^(n+1) - 1
        // n = (log(2) (m+1)) - 1
        let max_nodes = self.probabilities.len() as i32;
        i32::ilog2(max_nodes + 1) - 1
    }

    pub fn number_of_leaves(self: &Self) -> u32 {
        let number_of_levels = self.number_of_levels();
        u32::pow(2, number_of_levels)
    }
}
