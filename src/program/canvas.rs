use crate::Message;
use crate::project::maps::{LamellaSite, LamellaStatus};
use iced::advanced::image::Handle;
use iced::mouse::{self, Button, ScrollDelta};
use iced::widget::canvas;
use iced::widget::canvas::{Path, Program, Stroke, Text};
use iced::{Color, Point, Rectangle, Size, Vector};
use iced_graphics::geometry::Style;
use std::collections::BTreeMap;

//======================================== Canvas structs ========================================//
pub(crate) struct ImageCanvas<'a> {
    handle: Option<&'a Handle>,
    image_size: (f32, f32),
    rotation: f32,
    flipped_grid: bool,
    zoom: f32,
    pan: Vector,
}

pub(crate) struct OverlayCanvas<'a> {
    lamellae: Option<&'a Vec<LamellaSite>>,
    image_size: (f32, f32),
    rotation: f32,
    flipped_lamellae: bool,
    zoom: f32,
    pan: Vector,
}

struct Viewport {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    scale: f32,
    rotation: f32,
    flipped: bool,
}

#[derive(Default)]
pub(crate) struct CanvasState {
    prev_cursor: Option<Point>,
}

//========================================= Constructors =========================================//

impl<'a> ImageCanvas<'a> {
    pub(crate) fn new(
        handle: Option<&'a Handle>,
        image_size: (f32, f32),
        rotation: f32,
        flipped_grid: bool,
        zoom: f32,
        pan: Vector,
    ) -> Self {
        Self {
            handle,
            image_size,
            rotation,
            flipped_grid,
            zoom,
            pan,
        }
    }
}

impl<'a> OverlayCanvas<'a> {
    pub(crate) fn new(
        lamellae: Option<&'a Vec<LamellaSite>>,
        image_size: (f32, f32),
        rotation: f32,
        flipped_lamellae: bool,
        zoom: f32,
        pan: Vector,
    ) -> Self {
        Self {
            lamellae,
            image_size,
            rotation,
            flipped_lamellae,
            zoom,
            pan,
        }
    }
}

//======================================== Canvas program ========================================//

impl<'a> Program<Message> for ImageCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // Draw image if one is selected
        if let Some(handle) = self.handle {
            let viewport = Viewport::fit(
                bounds,
                self.image_size,
                20.0,
                self.rotation,
                self.flipped_grid,
                self.zoom,
                self.pan,
            );

            frame.with_save(|frame| {
                // Place stitched image to the center of the canvas
                let center = Point::new(
                    viewport.x + viewport.width / 2.0,
                    viewport.y + viewport.height / 2.0,
                );

                frame.translate(Vector::new(center.x, center.y));
                frame.rotate(self.rotation.to_radians());
                frame.translate(Vector::new(-center.x, -center.y));

                frame.draw_image(
                    Rectangle {
                        x: viewport.x,
                        y: viewport.y,
                        width: viewport.width,
                        height: viewport.height,
                    },
                    handle,
                );
            });
        }
        vec![frame.into_geometry()]
    }
}

impl<'a> Program<Message> for OverlayCanvas<'a> {
    type State = CanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if let canvas::Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) = event {
            state.prev_cursor = None;
            return Some(canvas::Action::capture());
        }

        // Ignore mouse events not on the canvas
        let pos = cursor.position_in(bounds)?;

        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                state.prev_cursor = Some(pos);
                Some(canvas::Action::capture())
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(last) = state.prev_cursor {
                    let delta = Vector::new(pos.x - last.x, pos.y - last.y);
                    state.prev_cursor = Some(pos);
                    return Some(canvas::Action::publish(Message::PanChanged(delta)).and_capture());
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let lines = match delta {
                    ScrollDelta::Lines { y, .. } => *y,
                    ScrollDelta::Pixels { y, .. } => *y / 50.0,
                };
                let factor = 1.1f32.powf(lines);
                let vp = Viewport::fit(
                    bounds,
                    self.image_size,
                    20.0,
                    self.rotation,
                    self.flipped_lamellae,
                    self.zoom,
                    self.pan,
                );
                let c = vp.center();
                let pan_delta = Vector::new(
                    (pos.x - c.x) * (1.0 - factor),
                    (pos.y - c.y) * (1.0 - factor),
                );
                Some(
                    canvas::Action::publish(Message::ZoomChanged { factor, pan_delta })
                        .and_capture(),
                )
            }
            _ => None,
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: iced::advanced::mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.position_over(bounds).is_none() {
            return mouse::Interaction::default();
        }

        if state.prev_cursor.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let viewport = Viewport::fit(
            bounds,
            self.image_size,
            20.0,
            self.rotation,
            self.flipped_lamellae,
            self.zoom,
            self.pan,
        );

        if let Some(lamellae) = self.lamellae {
            for lamella in lamellae {
                let p =
                    viewport.image_to_screen(Point::new(-lamella.position.x, lamella.position.y));

                match lamella.status {
                    LamellaStatus::Success | LamellaStatus::InProgress => {
                        frame.stroke(
                            &Path::circle(p, 8.0),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            },
                        );

                        frame.stroke(
                            &Path::line(Point::new(p.x - 8.0, p.y), Point::new(p.x + 8.0, p.y)),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            },
                        );

                        frame.stroke(
                            &Path::line(Point::new(p.x, p.y - 8.0), Point::new(p.x, p.y + 8.0)),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            },
                        );

                        self.draw_lamella_label(&mut frame, lamella, p)
                    }
                    _ => {}
                }
            }
            self.draw_legend(&mut frame, self.lamellae.unwrap());
        }

        vec![frame.into_geometry()]
    }
}

impl Viewport {
    fn fit(
        bounds: Rectangle,
        img_size: (f32, f32),
        margin: f32,
        rotation: f32,
        flipped: bool,
        zoom: f32,
        pan: Vector,
    ) -> Self {
        let avail_width = bounds.width - margin;
        let avail_height = bounds.height - margin;

        let scale = (avail_width / img_size.0).min(avail_height / img_size.1);
        let scale = scale * zoom;

        let width = img_size.0 * scale;
        let height = img_size.1 * scale;

        let x = (bounds.width - width) / 2.0 + pan.x;
        let y = (bounds.height - height) / 2.0 + pan.y;

        Self {
            x,
            y,
            width,
            height,
            scale,
            rotation,
            flipped,
        }
    }

    fn center(&self) -> Point {
        // Get the center of the image

        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    // Image coordinates -> Canvas coordinates
    fn image_to_screen(&self, point: Point) -> Point {
        let center = self.center();

        let scaled = Vector {
            x: point.x * self.scale,
            y: point.y * self.scale,
        };

        // Stitched image is built with a rotation of 0 degree but all data within a Maps project
        // are stored with a rotation of 5 degrees. Thus, it needs to be taken in account when placing
        // lamella sites. If image has been flipped, it needs to be rotated by -5 degrees.

        if self.flipped {
            let rotated = rotate_vector(scaled, (self.rotation - 5.0).to_radians());

            Point {
                x: center.x + rotated.x,
                y: center.y + rotated.y,
            }
        } else {
            let rotated = rotate_vector(scaled, (self.rotation + 5.0).to_radians());

            Point {
                x: center.x + rotated.x,
                y: center.y + rotated.y,
            }
        }
    }
}

impl<'a> OverlayCanvas<'a> {
    fn draw_legend(&self, frame: &mut canvas::Frame, lamellae: &[LamellaSite]) {
        let color_palette = lamellae
            .iter()
            .filter(|l| matches!(l.status, LamellaStatus::Success | LamellaStatus::InProgress))
            .map(|l| (l.angle as u32, l.color))
            .collect::<BTreeMap<_, _>>();

        let mut y = 20.0;

        for (angle, color) in &color_palette {
            frame.fill_rectangle(
                Point::new(20.0, y),
                Size::new(20.0, 20.0),
                color.unwrap_or(Color::BLACK),
            );

            frame.fill_text(Text {
                content: format!("{}°", angle),
                position: Point::new(50.0, y + 2.0),
                color: Color::WHITE,
                size: 14.0.into(),
                ..Text::default()
            });

            y += 30.0;
        }
    }

    fn draw_lamella_label(&self, frame: &mut canvas::Frame, lamella: &LamellaSite, p: Point) {
        frame.fill_text(Text {
            content: format!("{} - {}°", lamella.name, lamella.angle),
            position: Point::new(p.x + 15.0, p.y - 10.5),
            color: lamella.color.unwrap_or(Color::BLACK),
            size: 16.0.into(),
            ..Text::default()
        })
    }
}

fn rotate_vector(v: Vector, angle: f32) -> Vector {
    let cos = angle.cos();
    let sin = angle.sin();

    Vector {
        x: v.x * cos - v.y * sin,
        y: v.x * sin + v.y * cos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI}; // Import 90 and 180 degrees angles

    const EPS: f32 = 1e-3; // Epsilon tolerance for float comparison

    fn test_bounds() -> Rectangle {
        Rectangle {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 600.0,
        }
    }

    // Viewport centered at (400, 300) with a scale of 0.39
    fn test_viewport(rotation: f32, flipped: bool) -> Viewport {
        Viewport {
            x: 10.0,
            y: 10.0,
            width: 780.0,
            height: 580.0,
            scale: 0.39,
            rotation,
            flipped,
        }
    }

    fn assert_vector_close(actual: Vector, expected: Vector, eps: f32, context: &str) {
        assert!(
            (actual.x - expected.x).abs() < eps && (actual.y - expected.y).abs() < eps,
            "{context}: got ({}, {}), expected ({}, {})",
            actual.x,
            actual.y,
            expected.x,
            expected.y
        );
    }

    fn assert_point_close(actual: Point, expected: Point, eps: f32, context: &str) {
        assert!(
            (actual.x - expected.x).abs() < eps && (actual.y - expected.y).abs() < eps,
            "{context}: got ({}, {}), expected ({}, {})",
            actual.x,
            actual.y,
            expected.x,
            expected.y
        );
    }

    fn assert_viewport_close(
        actual: &Viewport,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        scale: f32,
        eps: f32,
    ) {
        assert!(
            (actual.x - x).abs() < eps
                && (actual.y - y).abs() < eps
                && (actual.width - width).abs() < eps
                && (actual.height - height).abs() < eps
                && (actual.scale - scale).abs() < eps,
            "viewport mismatch: got (x={}, y={}, width={}, height={}, scale={}), \
             expected (x={}, y={}, width={}, height={}, scale={})",
            actual.x,
            actual.y,
            actual.width,
            actual.height,
            actual.scale,
            x,
            y,
            width,
            height,
            scale
        );
    }

    //======================================== rotate_vector ========================================//

    #[test]
    fn rotate_vector_with_zero_angle_returns_the_vector_unchanged() {
        let rotated = rotate_vector(Vector::new(1.0, 0.0), 0.0);

        assert_eq!(rotated, Vector::new(1.0, 0.0));
    }

    #[test]
    fn rotate_vector_by_positive_quarter_turn_maps_x_axis_to_y_axis() {
        let rotated = rotate_vector(Vector::new(1.0, 0.0), FRAC_PI_2);

        assert_vector_close(
            rotated,
            Vector::new(0.0, 1.0),
            1e-6,
            "90 deg rotation of (1, 0)",
        );
    }

    #[test]
    fn rotate_vector_by_half_turn_maps_y_axis_to_negative_y_axis() {
        let rotated = rotate_vector(Vector::new(0.0, 1.0), PI);

        assert_vector_close(
            rotated,
            Vector::new(0.0, -1.0),
            1e-6,
            "180 deg rotation of (0, 1)",
        );
    }

    #[test]
    fn rotate_vector_by_negative_quarter_turn_maps_x_axis_to_negative_y_axis() {
        let rotated = rotate_vector(Vector::new(1.0, 0.0), -FRAC_PI_2);

        assert_vector_close(
            rotated,
            Vector::new(0.0, -1.0),
            1e-6,
            "-90 deg rotation of (1, 0)",
        );
    }

    #[test]
    fn rotate_vector_preserves_the_vector_length() {
        let rotated = rotate_vector(Vector::new(3.0, 4.0), 1.234);
        let length = (rotated.x * rotated.x + rotated.y * rotated.y).sqrt();

        assert!(
            (length - 5.0).abs() < 1e-4,
            "rotation changed the length: got {length}, expected 5.0"
        );
    }

    //========================================= Viewport::fit ======================================//

    #[test]
    fn fit_scales_a_small_image_up_to_the_height_limit_and_centers_it() {
        let viewport = Viewport::fit(
            test_bounds(),
            (400.0, 300.0),
            20.0,
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );

        // scale = min(780/400, 580/300) = 1.9333...
        assert_viewport_close(&viewport, 13.333, 10.0, 773.333, 580.0, 1.9333, EPS);
    }

    #[test]
    fn fit_scales_a_larger_image_down_to_fit_the_bounds() {
        let viewport = Viewport::fit(
            test_bounds(),
            (4000.0, 3000.0),
            20.0,
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );

        // scale = min(780/4000, 580/3000) = 0.19333...
        assert_viewport_close(&viewport, 13.333, 10.0, 773.333, 580.0, 0.1933, EPS);
    }

    #[test]
    fn fit_limits_a_wide_image_scale_by_the_available_width() {
        let viewport = Viewport::fit(
            test_bounds(),
            (2000.0, 500.0),
            20.0,
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );

        // scale = min(780/2000, 580/500) = 0.39
        assert_viewport_close(&viewport, 10.0, 202.5, 780.0, 195.0, 0.39, EPS);
    }

    #[test]
    fn fit_limits_a_tall_image_scale_by_the_available_height() {
        let viewport = Viewport::fit(
            test_bounds(),
            (500.0, 2000.0),
            20.0,
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );

        // scale = min(780/500, 580/2000) = 0.29
        assert_viewport_close(&viewport, 327.5, 10.0, 145.0, 580.0, 0.29, EPS);
    }

    #[test]
    fn fit_centers_the_image_within_the_bounds() {
        let viewport = Viewport::fit(
            test_bounds(),
            (400.0, 300.0),
            20.0,
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );

        assert_point_close(viewport.center(), Point::new(400.0, 300.0), EPS, "center");
    }

    //=================================== Viewport::image_to_screen ================================//

    #[test]
    fn image_to_screen_maps_the_image_origin_exactly_to_the_viewport_center() {
        let viewport = test_viewport(0.0, false);
        let p = viewport.image_to_screen(Point::new(0.0, 0.0));

        // Rotating the zero vector still gives the zero vector, so the origin lands
        // exactly on the center despite the 5 degree offset
        assert_eq!(p, Point::new(400.0, 300.0));
    }

    #[test]
    fn image_to_screen_rotates_by_rotation_plus_five_degrees_when_not_flipped() {
        let viewport = test_viewport(0.0, false);
        let p = viewport.image_to_screen(Point::new(100.0, 0.0));

        // Scaled to (39, 0), then rotated by +5 degrees
        let angle = 5.0f32.to_radians();
        let expected = Point::new(400.0 + 39.0 * angle.cos(), 300.0 + 39.0 * angle.sin());

        assert_point_close(p, expected, EPS, "rotation 0, not flipped");
    }

    #[test]
    fn image_to_screen_rotates_by_rotation_minus_five_degrees_when_flipped() {
        let viewport = test_viewport(0.0, true);
        let p = viewport.image_to_screen(Point::new(100.0, 0.0));

        // Scaled to (39, 0), then rotated by -5 degrees (flip-dependent 5 deg offset)
        let angle = (-5.0f32).to_radians();
        let expected = Point::new(400.0 + 39.0 * angle.cos(), 300.0 + 39.0 * angle.sin());

        assert_point_close(p, expected, EPS, "rotation 0, flipped");
    }

    #[test]
    fn image_to_screen_combines_a_ninety_degree_rotation_with_the_five_degree_offset() {
        // rotation is stored in degrees (see the -180..=180 slider and
        // frame.rotate(rotation.to_radians())), so 90 deg + 5 deg = 95 deg
        let viewport = test_viewport(90.0, false);
        let p = viewport.image_to_screen(Point::new(100.0, 0.0));

        let angle = 95.0f32.to_radians();
        let expected = Point::new(400.0 + 39.0 * angle.cos(), 300.0 + 39.0 * angle.sin());

        assert_point_close(p, expected, EPS, "rotation 90 deg, not flipped");
    }

    #[test]
    fn image_to_screen_scales_the_point_before_rotating_it() {
        let viewport = test_viewport(0.0, false);
        let p = viewport.image_to_screen(Point::new(0.0, 100.0));

        // Scaled to (0, 39), then rotated by +5 degrees
        let angle = 5.0f32.to_radians();
        let expected = Point::new(400.0 - 39.0 * angle.sin(), 300.0 + 39.0 * angle.cos());

        assert_point_close(p, expected, EPS, "rotation 0, not flipped, point (0, 100)");
    }

    //=================================== OverlayCanvas::update ==================================//

    #[test]
    fn update_pan_delta_is_in_canvas_local_coordinates_even_with_a_nonzero_bounds_origin() {
        let lamellae: Vec<LamellaSite> = Vec::new();
        let canvas_prog = OverlayCanvas::new(
            Some(&lamellae),
            (1000.0, 1000.0),
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );
        let mut state = CanvasState::default();

        // Bounds with a non-zero origin, e.g. below the toolbar + padding
        let bounds = Rectangle {
            x: 10.0,
            y: 60.0,
            width: 800.0,
            height: 600.0,
        };

        // Press at absolute (110, 160) -> canvas-local (100, 100)
        let press = canvas::Event::Mouse(mouse::Event::ButtonPressed(Button::Left));
        let cursor = iced::mouse::Cursor::Available(Point::new(110.0, 160.0));
        canvas_prog
            .update(&mut state, &press, bounds, cursor)
            .expect("press should be captured");
        assert_eq!(state.prev_cursor, Some(Point::new(100.0, 100.0)));

        // Move to absolute (115, 160) -> local (105, 100): delta must be (5, 0),
        // with no -bounds.origin jump on the first move after pressing
        let move_event = canvas::Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(115.0, 160.0),
        });
        let cursor = iced::mouse::Cursor::Available(Point::new(115.0, 160.0));
        let action = canvas_prog
            .update(&mut state, &move_event, bounds, cursor)
            .expect("drag move should publish a message");
        let (message, ..) = action.into_inner();
        match message {
            Some(Message::PanChanged(delta)) => assert_eq!(delta, Vector::new(5.0, 0.0)),
            other => panic!("expected PanChanged, got {:?}", other),
        }
    }

    #[test]
    fn update_ignores_mouse_events_outside_the_canvas_bounds() {
        let lamellae: Vec<LamellaSite> = Vec::new();
        let canvas_prog = OverlayCanvas::new(
            Some(&lamellae),
            (1000.0, 1000.0),
            0.0,
            false,
            1.0,
            Vector::new(0.0, 0.0),
        );
        let mut state = CanvasState::default();

        let bounds = Rectangle {
            x: 10.0,
            y: 60.0,
            width: 800.0,
            height: 600.0,
        };

        // Cursor over the toolbar (outside the canvas): press must be ignored
        let press = canvas::Event::Mouse(mouse::Event::ButtonPressed(Button::Left));
        let cursor = iced::mouse::Cursor::Available(Point::new(5.0, 20.0));
        let action = canvas_prog.update(&mut state, &press, bounds, cursor);
        assert!(action.is_none());
        assert_eq!(state.prev_cursor, None);

        // ...but releasing the button is still handled, to end any ongoing drag
        let release = canvas::Event::Mouse(mouse::Event::ButtonReleased(Button::Left));
        let action = canvas_prog.update(&mut state, &release, bounds, cursor);
        assert!(action.is_some());
        assert_eq!(state.prev_cursor, None);
    }
}
