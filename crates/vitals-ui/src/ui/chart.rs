//! The area chart: the grid, the ticks and the times, per series the translucent area under its line, and a hover
//! title over each measurement. A chart with no ticks and no times is a tile's: it fills its box and stretches.
//! The dot chart beside it: a reading of the last two hours as lit and unlit squares.

use leptos::prelude::*;

use crate::views::chart::{AreaChart, Series, area_path, line_path};
use crate::views::dots::DotsView;

/// A measurement that stands alone has no line to show: it is a dot this big
const DOT_RADIUS: f64 = 2.5;

/// A series: for each unbroken stretch the area first, so the line stands over it
fn series_view(series: Series, baseline: f64) -> impl IntoView {
    let Series {
        kind, stretches, ..
    } = series;
    stretches
        .into_iter()
        .filter_map(|stretch| {
            if let [(x, y)] = stretch.as_slice() {
                return Some(
                    view! { <circle class=format!("dot-{kind}") cx=*x cy=*y r=DOT_RADIUS /> }
                        .into_any(),
                );
            }
            let line = line_path(&stretch);
            (!line.is_empty()).then(|| {
                let area = area_path(&stretch, baseline);
                view! {
                    <path class=format!("area-{kind}") d=area />
                    <path class=format!("line-{kind}") d=line />
                }
                .into_any()
            })
        })
        .collect_view()
}

/// The chart in the frame it was scaled into. `class` names the plot's look; `stretch` lets it fill a box of another
/// shape (a tile's) instead of keeping its proportions.
#[component]
pub fn AreaChartFigure(
    chart: AreaChart,
    label: &'static str,
    #[prop(default = "plot")] class: &'static str,
    #[prop(optional)] stretch: bool,
) -> impl IntoView {
    let AreaChart {
        plot,
        ticks,
        times,
        series,
        hits,
    } = chart;
    let baseline = plot.baseline();
    view! {
        <svg
            class=class
            viewBox=format!("0 0 {} {}", plot.width, plot.height)
            preserveAspectRatio=stretch.then_some("none")
            role="img"
            aria-label=label
        >
            {ticks
                .into_iter()
                .map(|tick| {
                    view! {
                        <line class="chart-grid" x1=plot.left x2=plot.width y1=tick.y y2=tick.y />
                        <text class="chart-tick" x=plot.left - 8.0 y=tick.y + 4.0 text-anchor="end">{tick.label}</text>
                    }
                })
                .collect_view()}
            {times
                .into_iter()
                .map(|time| {
                    view! {
                        <text class="chart-tick" x=time.x y=plot.height - 4.0 text-anchor="middle">{time.label}</text>
                    }
                })
                .collect_view()}
            {series.into_iter().map(|series| series_view(series, baseline)).collect_view()}
            {hits
                .into_iter()
                .map(|point| {
                    view! {
                        <rect class="chart-hit" x=point.x y="0" width=point.width height=baseline>
                            <title>{point.title}</title>
                        </rect>
                    }
                })
                .collect_view()}
        </svg>
    }
}

/// The dot chart in the colour of the text around it: one path for the unlit squares, one for the lit
#[component]
pub fn DotsFigure(dots: DotsView) -> impl IntoView {
    let DotsView {
        width,
        height,
        lit,
        off,
        label,
    } = dots;
    view! {
        <svg class="dots" viewBox=format!("0 0 {width} {height}") role="img" aria-label=label>
            <path class="dots-off" d=off />
            <path class="dots-lit" d=lit />
        </svg>
    }
}
