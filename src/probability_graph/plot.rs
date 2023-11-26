use plotters::prelude::{BitMapBackend, ChartBuilder, Color, IntoDrawingArea, IntoSegmentedCoord, LabelAreaPosition, Rectangle, RED, SegmentValue, WHITE};
use crate::probability_graph::probability_data_point::ProbabilityDataPoint;

pub fn plot_distribution(success_distribution: &Vec<ProbabilityDataPoint>) {
    let root_area = BitMapBackend::new("images/plot.png", (1024, 768))
        .into_drawing_area();
    root_area.fill(&WHITE).unwrap();

    let domain_max = (success_distribution.len() - 1) as i32;
    let mut ctx = ChartBuilder::on(&root_area)
        .set_label_area_size(LabelAreaPosition::Left, 60)
        .set_label_area_size(LabelAreaPosition::Bottom, 60)
        .caption("Dice Pool Probability", ("sans-serif", 40))
        .build_cartesian_2d((0..domain_max).into_segmented(), 0..100)
        .unwrap();

    ctx
        .configure_mesh()
        .x_label_style(("sans-serif", 20))
        .y_label_style(("sans-serif", 20))
        .y_desc("Probability")
        .x_desc("Number of Successes")
        .axis_desc_style(("sans-serif", 24))
        .draw()
        .unwrap();

    let pairs: Vec<(i32, i32)> = success_distribution.into_iter().map(|p| {
        let x = p.number_of_successes() as i32;
        let y = p.probability().to_percentage() as i32;
        (x, y)
    }).collect();

    ctx.draw_series(pairs.iter().map(|(x, y)| {
        let x0 = SegmentValue::Exact(*x);
        let x1 = SegmentValue::Exact(*x + 1);
        let mut bar = Rectangle::new([(x0, 0), (x1, *y)], RED.filled());
        bar.set_margin(0, 0, 5, 5);
        bar
    }))
        .unwrap();
}