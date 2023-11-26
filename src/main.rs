mod probability_graph;

extern crate core;

use probability_graph::die::Die;
use probability_graph::graph::Graph;
use crate::probability_graph::plot::plot_distribution;

// So we need to calculate all the possible successes of all the possible combinations of dice
// i.e. if we had all the same dice sides, we could use combinatorics (n choose k),
// if we have 3d6 and they all succeed on a 5 or 6, the overall unordered probability space is:
// (2/3 * 2/3 * 2/3) for no successes (8/27)
// (1/3 * 2/3 * 2/3) for one success (4/27)
// (1/3 * 1/3 * 2/3) for two successes (2/27)
// (1/3 * 1/3 * 1/3) for three successes (1/27)
// plus all the combinations (first die is a success vs. failure, etc)
// but we get different sized dice with different win probabilities
// i.e. 1d8 with a win ratio of 1/2 and a 1d10 with a win ratio of 1/5, etc
// This forms a graph. first die success vs. first die failure, second die success vs failure, etc
// To get the entire probability space, you would have to traverse every branch of that graph

fn main() {
    let dice_pool = [
        Die::new(6, 4),
        Die::new(4, 3),
        Die::new(8, 6),
    ];
    let mut graph = Graph::new(&dice_pool);
    graph.build_probabilities_distribution();
    plot_distribution(graph.distribution());
}