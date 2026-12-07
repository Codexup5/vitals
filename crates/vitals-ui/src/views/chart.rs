//! The area chart as data: the paths of each series, a line and its closed area down to the baseline, one pair per
//! unbroken stretch, and the grid, the labels and the hover targets the screen computed around them.

use std::fmt::Write;

use crate::views::network::{Point, Tick, TimeLabel};

/// One series: its kind names the colour (`area-<kind>`, `line-<kind>`), its label the legend word, and each stretch
/// is an unbroken run of `(x, y)` points, oldest first
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub kind: &'static str,
    pub label: &'static str,
    pub stretches: Vec<Vec<(f64, f64)>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AreaChart {
    pub ticks: Vec<Tick>,
    pub times: Vec<TimeLabel>,
    pub series: Vec<Series>,
    pub hits: Vec<Point>,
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
            label: "CPU",
            stretches: Vec::new(),
        };
        assert!(
            series
                .stretches
                .iter()
                .all(|stretch| line_path(stretch).is_empty())
        );
    }
}
