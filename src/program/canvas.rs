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

pub struct OverlayCanvas<'a> {
    lamellae: Option<&'a Vec<LamellaSite>>,
    image_size: (f32, f32),
    rotation: f32,
    flipped_lamellae: bool,
    zoom: f32,
    pan: Vector,
}

pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub rotation: f32,
    pub flipped: bool,
}

#[derive(Default)]
pub struct CanvasState {
    pub prev_cursor: Option<Point>,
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
    pub fn new(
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
    pub fn fit(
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

    pub fn center(&self) -> Point {
        // Get the center of the image

        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    // Image coordinates -> Canvas coordinates
    pub fn image_to_screen(&self, point: Point) -> Point {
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

pub fn rotate_vector(v: Vector, angle: f32) -> Vector {
    let cos = angle.cos();
    let sin = angle.sin();

    Vector {
        x: v.x * cos - v.y * sin,
        y: v.x * sin + v.y * cos,
    }
}
