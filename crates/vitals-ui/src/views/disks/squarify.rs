//! The squarified treemap layout: a rectangle for each value, its area the share of the whole.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The worst aspect ratio of a row laid along a side of this length (Bruls, Huizing, van Wijk).
fn worst_ratio(areas: &[f64], side: f64) -> f64 {
    let sum: f64 = areas.iter().sum();
    let largest = areas.iter().copied().fold(f64::MIN, f64::max);
    let smallest = areas.iter().copied().fold(f64::MAX, f64::min);
    f64::max(
        side * side * largest / (sum * sum),
        sum * sum / (side * side * smallest),
    )
}

fn place_row(row: &[(usize, f64)], rect: Rect, placed: &mut Vec<(usize, Rect)>) -> Rect {
    let sum: f64 = row.iter().map(|(_, area)| area).sum();
    if rect.width >= rect.height {
        let column = sum / rect.height;
        let mut y = rect.y;
        for (index, area) in row {
            let height = area / column;
            placed.push((
                *index,
                Rect {
                    x: rect.x,
                    y,
                    width: column,
                    height,
                },
            ));
            y += height;
        }
        Rect {
            x: rect.x + column,
            width: rect.width - column,
            ..rect
        }
    } else {
        let line = sum / rect.width;
        let mut x = rect.x;
        for (index, area) in row {
            let width = area / line;
            placed.push((
                *index,
                Rect {
                    x,
                    y: rect.y,
                    width,
                    height: line,
                },
            ));
            x += width;
        }
        Rect {
            y: rect.y + line,
            height: rect.height - line,
            ..rect
        }
    }
}

/// Squarified treemap: each value gets a rectangle whose area is its share of the whole, as square as the row
/// allows. Returns the index of each placed value with its rectangle; zero values get none.
#[allow(
    clippy::cast_precision_loss,
    reason = "sizes are shown as areas, not counted"
)]
pub fn squarify(values: &[u64], bounds: Rect) -> Vec<(usize, Rect)> {
    let total: u64 = values.iter().sum();
    if total == 0 {
        return Vec::new();
    }
    let scale = bounds.width * bounds.height / total as f64;
    let mut weighted: Vec<(usize, f64)> = values
        .iter()
        .enumerate()
        .filter(|(_, value)| **value > 0)
        .map(|(index, value)| (index, *value as f64 * scale))
        .collect();
    weighted.sort_by(|left, right| right.1.total_cmp(&left.1));

    let mut placed = Vec::with_capacity(weighted.len());
    let mut rect = bounds;
    let mut row: Vec<(usize, f64)> = Vec::new();
    for entry in weighted {
        let side = rect.width.min(rect.height);
        let areas: Vec<f64> = row.iter().map(|(_, area)| *area).collect();
        let mut grown = areas.clone();
        grown.push(entry.1);
        if row.is_empty() || worst_ratio(&grown, side) <= worst_ratio(&areas, side) {
            row.push(entry);
        } else {
            rect = place_row(&row, rect, &mut placed);
            row = vec![entry];
        }
    }
    if !row.is_empty() {
        place_row(&row, rect, &mut placed);
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1000.0,
        height: 500.0,
    };

    fn overlaps(left: &Rect, right: &Rect) -> bool {
        let epsilon = 1e-6;
        left.x + epsilon < right.x + right.width
            && right.x + epsilon < left.x + left.width
            && left.y + epsilon < right.y + right.height
            && right.y + epsilon < left.y + left.height
    }

    #[test]
    fn gives_each_value_its_share_of_the_area_and_stays_inside_the_bounds() {
        let values = [600, 300, 100];
        let placed = squarify(&values, BOUNDS);
        assert_eq!(placed.len(), 3);
        for (index, rect) in &placed {
            let share = f64::from(u32::try_from(values[*index]).unwrap()) / 1000.0;
            assert!((rect.width * rect.height - share * 500_000.0).abs() < 1e-6);
            assert!(rect.x >= 0.0 && rect.y >= 0.0);
            assert!(rect.x + rect.width <= 1000.0 + 1e-6 && rect.y + rect.height <= 500.0 + 1e-6);
        }
    }

    #[test]
    fn never_overlaps_two_tiles() {
        let values: Vec<u64> = (1..=40).map(|value| value * 37 % 101 + 1).collect();
        let placed = squarify(&values, BOUNDS);
        for (index, (_, left)) in placed.iter().enumerate() {
            for (_, right) in &placed[index + 1..] {
                assert!(!overlaps(left, right));
            }
        }
    }

    #[test]
    fn keeps_tiles_near_square_unlike_plain_slices() {
        let placed = squarify(
            &[1, 1, 1, 1],
            Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        );
        for (_, rect) in placed {
            assert!((rect.width / rect.height - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn drops_empty_values_and_an_empty_list() {
        assert_eq!(squarify(&[], BOUNDS).len(), 0);
        assert_eq!(squarify(&[0, 0], BOUNDS).len(), 0);
        assert_eq!(squarify(&[0, 5], BOUNDS).len(), 1);
    }
}
