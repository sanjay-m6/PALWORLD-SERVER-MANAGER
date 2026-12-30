//! Canvas-backed Sparkline, LineChart, and CircularProgress widgets.
//! Purely presentational: accept samples from caller with safe empty/constant handling.

use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::{mouse, Color, Element, Length, Point, Rectangle};
use psm_theme::ThemeConfig;

#[derive(Debug, Clone)]
pub struct LineChartSeries {
    pub label: String,
    pub samples: Vec<Option<f32>>,
    pub color: Color,
}

#[derive(Debug)]
struct SparklineProgram {
    samples: Vec<f32>,
    color: Color,
}

impl<M> canvas::Program<M> for SparklineProgram {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if self.samples.len() >= 2 {
            let min = self.samples.iter().copied().fold(f32::INFINITY, f32::min);
            let max = self
                .samples
                .iter()
                .copied()
                .fold(f32::NEG_INFINITY, f32::max);
            let span = (max - min).max(1.0);
            let pad = 3.0;
            let w = (bounds.width - pad * 2.0).max(1.0);
            let h = (bounds.height - pad * 2.0).max(1.0);
            let step = w / (self.samples.len() - 1) as f32;

            let path = Path::new(|b| {
                for (i, &v) in self.samples.iter().enumerate() {
                    let x = pad + i as f32 * step;
                    let norm = if (max - min).abs() < f32::EPSILON {
                        0.5
                    } else {
                        (v - min) / span
                    };
                    let y = pad + h * (1.0 - norm);
                    if i == 0 {
                        b.move_to(Point::new(x, y));
                    } else {
                        b.line_to(Point::new(x, y));
                    }
                }
            });
            frame.stroke(
                &path,
                Stroke::default().with_color(self.color).with_width(2.0),
            );
        }
        vec![frame.into_geometry()]
    }
}

pub fn sparkline<'a, M: 'a>(samples: Vec<f32>, color: Color, height: f32) -> Element<'a, M> {
    Canvas::new(SparklineProgram { samples, color })
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .into()
}

#[derive(Debug)]
struct LineChartProgram {
    series: Vec<LineChartSeries>,
    grid_color: Color,
}

impl<M> canvas::Program<M> for LineChartProgram {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let pad = 12.0;
        let w = (bounds.width - pad * 2.0).max(1.0);
        let h = (bounds.height - pad * 2.0).max(1.0);

        // Horizontal guide lines
        for i in 0..=4 {
            let y = pad + h * (i as f32 / 4.0);
            let grid = Path::line(Point::new(pad, y), Point::new(pad + w, y));
            frame.stroke(
                &grid,
                Stroke::default()
                    .with_color(self.grid_color)
                    .with_width(1.0),
            );
        }

        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        let mut max_len = 0usize;
        for s in &self.series {
            max_len = max_len.max(s.samples.len());
            for v in s.samples.iter().flatten() {
                min = min.min(*v);
                max = max.max(*v);
            }
        }
        if !min.is_finite() || !max.is_finite() || max_len < 2 {
            return vec![frame.into_geometry()];
        }
        let is_constant = (max - min).abs() < f32::EPSILON;
        let span = (max - min).max(1.0);
        let step = w / (max_len - 1) as f32;

        for s in &self.series {
            let path = Path::new(|b| {
                let mut pen_down = false;
                for (i, sample) in s.samples.iter().enumerate() {
                    if let Some(v) = sample {
                        let x = pad + i as f32 * step;
                        let norm = if is_constant { 0.5 } else { (*v - min) / span };
                        let y = pad + h * (1.0 - norm);
                        if !pen_down {
                            b.move_to(Point::new(x, y));
                            pen_down = true;
                        } else {
                            b.line_to(Point::new(x, y));
                        }
                    } else {
                        pen_down = false;
                    }
                }
            });
            frame.stroke(&path, Stroke::default().with_color(s.color).with_width(2.2));
        }

        vec![frame.into_geometry()]
    }
}

pub fn line_chart<'a, M: 'a>(
    cfg: &ThemeConfig,
    series: Vec<LineChartSeries>,
    height: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    Canvas::new(LineChartProgram {
        series,
        grid_color: iced::Color {
            a: 0.28,
            ..c.border_subtle
        },
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

#[derive(Debug)]
struct CircularProgressProgram {
    fraction: f32,
    track: Color,
    arc: Color,
}

impl<M> canvas::Program<M> for CircularProgressProgram {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let radius = (bounds.width.min(bounds.height) / 2.0 - 5.0).max(4.0);
        let track_path = Path::circle(center, radius);
        frame.stroke(
            &track_path,
            Stroke::default().with_color(self.track).with_width(5.0),
        );
        let clamped = self.fraction.clamp(0.0, 1.0);
        if clamped > 0.005 {
            let sweep = clamped * std::f32::consts::TAU;
            let start = -std::f32::consts::FRAC_PI_2;
            let arc_path = Path::new(|b| {
                let steps = ((clamped * 48.0).ceil() as usize).max(2);
                for i in 0..=steps {
                    let ang = start + sweep * (i as f32 / steps as f32);
                    let pt =
                        Point::new(center.x + radius * ang.cos(), center.y + radius * ang.sin());
                    if i == 0 {
                        b.move_to(pt);
                    } else {
                        b.line_to(pt);
                    }
                }
            });
            frame.stroke(
                &arc_path,
                Stroke::default().with_color(self.arc).with_width(5.0),
            );
        }
        vec![frame.into_geometry()]
    }
}

pub fn circular_progress<'a, M: 'a>(cfg: &ThemeConfig, fraction: f32, size: f32) -> Element<'a, M> {
    let c = cfg.colors();
    Canvas::new(CircularProgressProgram {
        fraction,
        track: iced::Color {
            a: 0.35,
            ..c.border_default
        },
        arc: c.accent,
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
}

/// Pure helper computing safe chart bounds for empty, constant, and missing-sample series.
pub fn compute_series_bounds(samples: &[Option<f32>]) -> Option<(f32, f32)> {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for v in samples.iter().flatten() {
        min = min.min(*v);
        max = max.max(*v);
    }
    if min.is_finite() && max.is_finite() {
        Some((min, max))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_empty_and_constant_series() {
        assert_eq!(compute_series_bounds(&[]), None);
        assert_eq!(compute_series_bounds(&[None, None]), None);
        assert_eq!(
            compute_series_bounds(&[Some(5.0), Some(5.0)]),
            Some((5.0, 5.0))
        );
        assert_eq!(
            compute_series_bounds(&[Some(2.0), None, Some(9.0)]),
            Some((2.0, 9.0))
        );
    }
}
