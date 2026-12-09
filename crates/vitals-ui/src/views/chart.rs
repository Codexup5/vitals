//! The area chart as data: the paths of each series, a line and its closed area down to the baseline, one pair per
//! unbroken stretch, and the grid, the labels and the hover targets the screen computed around them.

use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub y: f64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeLabel {
    pub x: f64,
    pub label: String,
}

/// A hover target over one measurement: its column of the plot and what it says
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: f64,
    pub width: f64,
    pub title: String,
}

/// One series: its kind names the colour (`area-<kind>`, `line-<kind>`), its label the legend word, and each stretch
/// is an unbroken run of `(x, y)` points, oldest first
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub kind: &'static str,
    pub label: String,
    pub stretches: Vec<Vec<(f64, f64)>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AreaChart {
    /// The frame it was scaled into: the figure draws the same one
    pub plot: Plot,
    pub ticks: Vec<Tick>,
    pub times: Vec<TimeLabel>,
    pub series: Vec<Series>,
    pub hits: Vec<Point>,
}

/// The frame of the plot inside its drawing: the margins keep room for the tick labels (left) and the time labels
/// (bottom)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plot {
    pub width: f64,
    pub height: f64,
    pub left: f64,
    pub top: f64,
    pub bottom: f64,
}

/// The plot of a full chart: 720 by 200 with room for the tick labels (left) and the time labels (bottom)
pub const DEFAULT_PLOT: Plot = Plot {
    width: 720.0,
    height: 200.0,
    left: 48.0,
    top: 8.0,
    bottom: 24.0,
};

impl Plot {
    /// Where the plot ends and the time labels begin
    pub const fn baseline(&self) -> f64 {
        self.height - self.bottom
    }
}

/// One series as measured: `(x, value)` points, oldest first, a missing value breaks the line
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesInput {
    pub kind: &'static str,
    pub label: String,
    pub points: Vec<(f64, Option<f64>)>,
}

/// What a screen gives the builder: the data space (`x_from..x_to`, `0..y_max`) and the labels placed in it
#[derive(Debug, Clone, PartialEq)]
pub struct ChartInput {
    pub plot: Plot,
    pub x_from: f64,
    pub x_to: f64,
    pub y_max: f64,
    /// A gap in x above this breaks a line
    pub max_gap: f64,
    pub series: Vec<SeriesInput>,
    pub ticks: Vec<(f64, String)>,
    pub times: Vec<(f64, String)>,
    pub hits: Vec<(f64, String)>,
}

/// The smallest of 1, 2, 5, 10, 20, 50… not below the value: the top tick is a round number.
pub fn nice_ceiling(value: u32) -> u32 {
    if value <= 1 {
        return 1;
    }
    let mut magnitude = 1;
    while magnitude * 10 <= value {
        magnitude *= 10;
    }
    [1, 2, 5, 10]
        .into_iter()
        .map(|multiple| multiple * magnitude)
        .find(|step| *step >= value)
        .unwrap_or(10 * magnitude)
}

/// Scales the data of a screen into the drawing: every value to its pixel, the lines broken where the data is, a
/// stretch of one point kept (the figure draws it as a dot).
#[allow(
    clippy::cast_precision_loss,
    reason = "the number of hits is far below f64's exact range"
)]
pub fn area_chart(input: ChartInput) -> AreaChart {
    let ChartInput {
        plot,
        x_from,
        x_to,
        y_max,
        max_gap,
        series,
        ticks,
        times,
        hits,
    } = input;
    let span = x_to - x_from;
    let x_of = |x: f64| {
        if span > 0.0 {
            plot.left + (x - x_from) / span * (plot.width - plot.left)
        } else {
            plot.left
        }
    };
    let y_of = |value: f64| {
        let share = if y_max > 0.0 {
            value.min(y_max) / y_max
        } else {
            0.0
        };
        plot.top + (plot.height - plot.top - plot.bottom) * (1.0 - share)
    };
    let column = (plot.width - plot.left) / hits.len().max(1) as f64;

    AreaChart {
        plot,
        ticks: ticks
            .into_iter()
            .map(|(value, label)| Tick {
                y: y_of(value),
                label,
            })
            .collect(),
        times: times
            .into_iter()
            .map(|(x, label)| TimeLabel { x: x_of(x), label })
            .collect(),
        series: series
            .into_iter()
            .map(|input| Series {
                kind: input.kind,
                label: input.label,
                stretches: stretches_of(&input.points, max_gap, &x_of, &y_of),
            })
            .collect(),
        hits: hits
            .into_iter()
            .map(|(x, title)| Point {
                x: x_of(x) - column / 2.0,
                width: column,
                title,
            })
            .collect(),
    }
}

fn stretches_of(
    points: &[(f64, Option<f64>)],
    max_gap: f64,
    x_of: &impl Fn(f64) -> f64,
    y_of: &impl Fn(f64) -> f64,
) -> Vec<Vec<(f64, f64)>> {
    let mut stretches: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut last_x: Option<f64> = None;
    for (x, value) in points {
        let Some(value) = value else {
            last_x = None;
            continue;
        };
        if last_x.is_none_or(|last| x - last > max_gap) {
            stretches.push(Vec::new());
        }
        if let Some(stretch) = stretches.last_mut() {
            stretch.push((x_of(*x), y_of(*value)));
        }
        last_x = Some(*x);
    }
    stretches
}

fn segments(points: &[(f64, f64)]) -> String {
    let mut path = String::new();
    for (index, (x, y)) in points.iter().enumerate() {
        let _ = write!(path, "{}{x} {y}", if index == 0 { 'M' } else { 'L' });
    }
    path
}

/// The path of a line through the points; one point is no line, and gives an empty path.
pub fn line_path(points: &[(f64, f64)]) -> String {
    if points.len() < 2 {
        return String::new();
    }
    segments(points)
}

/// The path of the same line closed down to `baseline`; one point is no area, and gives an empty path.
pub fn area_path(points: &[(f64, f64)], baseline: f64) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return String::new();
    };
    if points.len() < 2 {
        return String::new();
    }
    format!(
        "{}L{} {baseline}L{} {baseline}Z",
        segments(points),
        last.0,
        first.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const POINTS: [(f64, f64); 3] = [(0.0, 10.0), (10.0, 20.0), (20.0, 5.0)];

    #[test]
    fn a_line_goes_through_the_points() {
        assert_eq!(line_path(&POINTS), "M0 10L10 20L20 5");
    }

    #[test]
    fn an_area_closes_the_line_down_to_the_baseline() {
        assert_eq!(area_path(&POINTS, 100.0), "M0 10L10 20L20 5L20 100L0 100Z");
    }

    #[test]
    fn one_point_gives_no_path() {
        assert_eq!(line_path(&[(0.0, 10.0)]), "");
        assert_eq!(area_path(&[(0.0, 10.0)], 100.0), "");
    }

    #[test]
    fn an_empty_stretch_list_gives_none() {
        assert_eq!(line_path(&[]), "");
        assert_eq!(area_path(&[], 100.0), "");
        let series = Series {
            kind: "cpu",
            label: "CPU".to_owned(),
            stretches: Vec::new(),
        };
        assert!(
            series
                .stretches
                .iter()
                .all(|stretch| line_path(stretch).is_empty())
        );
    }

    #[test]
    fn the_top_tick_is_a_round_number() {
        for (value, ceiling) in [(0, 1), (7, 10), (11, 20), (30, 50)] {
            assert_eq!(nice_ceiling(value), ceiling, "{value}");
        }
    }

    #[test]
    fn scales_the_data_into_the_plot_and_breaks_the_line_at_a_hole_and_a_gap() {
        let chart = area_chart(ChartInput {
            plot: Plot {
                width: 120.0,
                height: 60.0,
                left: 20.0,
                top: 0.0,
                bottom: 20.0,
            },
            x_from: 0.0,
            x_to: 100.0,
            y_max: 10.0,
            max_gap: 10.0,
            series: vec![SeriesInput {
                kind: "cpu",
                label: "CPU".to_owned(),
                points: vec![
                    (0.0, Some(0.0)),
                    (10.0, Some(10.0)),
                    (20.0, None),
                    (30.0, Some(5.0)),
                    (40.0, Some(5.0)),
                    (100.0, Some(10.0)),
                ],
            }],
            ticks: vec![(5.0, "5".to_owned())],
            times: vec![(50.0, "m".to_owned())],
            hits: vec![(0.0, "a".to_owned()), (100.0, "b".to_owned())],
        });
        assert_eq!(
            chart.series[0].stretches,
            vec![
                vec![(20.0, 40.0), (30.0, 0.0)],
                vec![(50.0, 20.0), (60.0, 20.0)],
                vec![(120.0, 0.0)],
            ]
        );
        assert_eq!(
            chart.ticks,
            vec![Tick {
                y: 20.0,
                label: "5".to_owned()
            }]
        );
        assert_eq!(
            chart.times,
            vec![TimeLabel {
                x: 70.0,
                label: "m".to_owned()
            }]
        );
        assert_eq!(
            chart.hits,
            vec![
                Point {
                    x: -5.0,
                    width: 50.0,
                    title: "a".to_owned()
                },
                Point {
                    x: 95.0,
                    width: 50.0,
                    title: "b".to_owned()
                },
            ]
        );
    }
}
