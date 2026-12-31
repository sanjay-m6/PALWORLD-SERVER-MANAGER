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

/// Interactive area+line chart with fixed optional Y bounds, honest `None` gaps,
/// subtle translucent area fill, endpoint dot, and hover crosshair inspection.
#[derive(Debug)]
struct AreaLineChartProgram {
    samples: Vec<Option<f32>>,
    color: Color,
    grid_color: Color,
    label_color: Color,
    y_min: f32,
    y_max: f32,
    unit_suffix: String,
}

impl<M> canvas::Program<M> for AreaLineChartProgram {
    type State = Option<Point>;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        if let canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) = event {
            let next = cursor.position_in(bounds);
            if *state != next {
                *state = next;
                return Some(canvas::Action::request_redraw());
            }
        } else if let canvas::Event::Mouse(mouse::Event::CursorLeft) = event {
            if state.is_some() {
                *state = None;
                return Some(canvas::Action::request_redraw());
            }
        }
        None
    }

    fn draw(
        &self,
        hover: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let pad_left = 38.0_f32;
        let pad_right = 12.0_f32;
        let pad_top = 12.0_f32;
        let pad_bottom = 18.0_f32;
        let w = (bounds.width - pad_left - pad_right).max(1.0);
        let h = (bounds.height - pad_top - pad_bottom).max(1.0);
        let baseline_y = pad_top + h;
        let span = (self.y_max - self.y_min).max(1.0);

        // Horizontal guide lines + axis labels (0%, 50%, 100%).
        for i in 0..=4 {
            let frac = i as f32 / 4.0;
            let y = pad_top + h * (1.0 - frac);
            let grid = Path::line(Point::new(pad_left, y), Point::new(pad_left + w, y));
            frame.stroke(
                &grid,
                Stroke::default()
                    .with_color(self.grid_color)
                    .with_width(1.0),
            );
            if i % 2 == 0 {
                let val = self.y_min + span * frac;
                frame.fill_text(canvas::Text {
                    content: format!("{val:.0}{}", self.unit_suffix),
                    position: Point::new(4.0, y - 6.0),
                    color: self.label_color,
                    size: iced::Pixels(10.0),
                    ..canvas::Text::default()
                });
            }
        }

        let valid_count = self.samples.iter().filter(|v| v.is_some()).count();
        if valid_count == 0 {
            return vec![frame.into_geometry()];
        }

        let denom = self.samples.len().saturating_sub(1).max(1) as f32;
        let to_point = |idx: usize, v: f32| -> Point {
            let x = if self.samples.len() == 1 {
                pad_left + w
            } else {
                pad_left + w * (idx as f32 / denom)
            };
            let norm = ((v - self.y_min) / span).clamp(0.0, 1.0);
            Point::new(x, pad_top + h * (1.0 - norm))
        };

        // Partition into contiguous non-None segments so gaps are never falsely bridged.
        let mut segments: Vec<Vec<Point>> = Vec::new();
        let mut current: Vec<Point> = Vec::new();
        for (idx, sample) in self.samples.iter().enumerate() {
            if let Some(v) = sample.filter(|v| v.is_finite()) {
                current.push(to_point(idx, v));
            } else if !current.is_empty() {
                segments.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            segments.push(current);
        }

        let fill_color = Color {
            a: 0.16,
            ..self.color
        };
        for seg in &segments {
            if seg.len() >= 2 {
                let area = Path::new(|b| {
                    b.move_to(Point::new(seg[0].x, baseline_y));
                    for pt in seg {
                        b.line_to(*pt);
                    }
                    b.line_to(Point::new(seg[seg.len() - 1].x, baseline_y));
                    b.close();
                });
                frame.fill(&area, fill_color);

                let line = Path::new(|b| {
                    b.move_to(seg[0]);
                    for pt in &seg[1..] {
                        b.line_to(*pt);
                    }
                });
                frame.stroke(
                    &line,
                    Stroke::default().with_color(self.color).with_width(2.0),
                );
            } else if let Some(&pt) = seg.first() {
                frame.fill(&Path::circle(pt, 3.2), self.color);
            }
        }

        // Latest sample endpoint indicator dot.
        if let Some(last_pt) = segments.last().and_then(|s| s.last()).copied() {
            frame.fill(
                &Path::circle(last_pt, 5.5),
                Color {
                    a: 0.24,
                    ..self.color
                },
            );
            frame.fill(&Path::circle(last_pt, 3.0), self.color);
        }

        // Hover crosshair inspection.
        if let Some(cursor_pt) = *hover {
            if cursor_pt.x >= pad_left && cursor_pt.x <= pad_left + w && self.samples.len() >= 2 {
                let t = ((cursor_pt.x - pad_left) / w).clamp(0.0, 1.0);
                let idx = (t * denom).round() as usize;
                if let Some(Some(v)) = self.samples.get(idx).copied() {
                    if v.is_finite() {
                        let pt = to_point(idx, v);
                        let guide =
                            Path::line(Point::new(pt.x, pad_top), Point::new(pt.x, baseline_y));
                        frame.stroke(
                            &guide,
                            Stroke::default()
                                .with_color(Color {
                                    a: 0.5,
                                    ..self.label_color
                                })
                                .with_width(1.0),
                        );
                        frame.fill(&Path::circle(pt, 4.0), self.color);
                        let label_x = if pt.x > pad_left + w * 0.78 {
                            pt.x - 52.0
                        } else {
                            pt.x + 8.0
                        };
                        frame.fill_text(canvas::Text {
                            content: format!("{v:.1}{}", self.unit_suffix),
                            position: Point::new(label_x, (pt.y - 16.0).max(pad_top)),
                            color: self.color,
                            size: iced::Pixels(10.5),
                            ..canvas::Text::default()
                        });
                    }
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

/// Renders an interactive real-time area+line chart with honest gap handling and hover readout.
pub fn area_line_chart<'a, M: 'a>(
    cfg: &ThemeConfig,
    samples: Vec<Option<f32>>,
    color: Color,
    y_min: f32,
    y_max: f32,
    unit_suffix: impl Into<String>,
    height: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    Canvas::new(AreaLineChartProgram {
        samples,
        color,
        grid_color: Color {
            a: 0.25,
            ..c.border_subtle
        },
        label_color: c.text_muted,
        y_min,
        y_max: y_max.max(y_min + 1.0),
        unit_suffix: unit_suffix.into(),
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
