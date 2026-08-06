use std::collections::HashMap;
use iced::{Color, Point, Radians, Rectangle, Vector};
use iced::advanced::image::{Handle, Image};
use iced::widget::canvas;
use iced::widget::canvas::{Path, Program, Text};
use crate::Message;
use crate::project::maps::{GridData, LamellaSite};

//======================================== Canvas structs ========================================//
pub(crate) struct ImageCanvas<'a> {
    handle: Option<&'a Handle>,
    image_size: (f32, f32),
    rotation: f32,
}

pub(crate) struct OverlayCanvas<'a> {
    lamellae: Option<&'a Vec<LamellaSite>>,
    image_size: (f32, f32),
    rotation: f32,
}

struct Viewport {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    scale: f32,
    rotation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Site {
    x: i32,
    y: i32,
}

//========================================= Constructors =========================================//

impl<'a> ImageCanvas<'a> {
    pub(crate) fn new(
        handle: Option<&'a Handle>,
        image_size: (f32, f32),
        rotation: f32,
    ) -> Self {
        Self {
            handle,
            image_size,
            rotation,
        }
    }
}

impl<'a> OverlayCanvas<'a> {
    pub(crate) fn new(
        lamellae: Option<&'a Vec<LamellaSite>>,
        image_size: (f32, f32),
        rotation: f32,
    ) -> Self {
        Self {
            lamellae,
            image_size,
            rotation,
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
            );

            frame.with_save(|frame| {
                // Place stitched image to the center of the canvas
                let center = Point::new(
                    viewport.x + viewport.width / 2.0,
                    viewport.y + viewport.height / 2.0,
                );

                frame.translate(Vector::new(center.x, center.y));
                frame.rotate(self.rotation);
                frame.translate(Vector::new(-center.x, -center.y));

                frame.draw_image(
                    Rectangle {
                        x: viewport.x,
                        y: viewport.y + 50.0,
                        width: viewport.width,
                        height: viewport.height,
                    },
                    handle,
                );
            });
        }
        vec!{frame.into_geometry()}
    }
}

impl<'a> Program<Message> for OverlayCanvas<'a> {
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

        let viewport = Viewport::fit(
            bounds,
            self.image_size,
            20.0,
            self.rotation,
        );

        if self.lamellae.is_some() {
            for lamella in self.lamellae.unwrap() {
                let p = viewport.image_to_screen(Point::new(
                    -lamella.position.x,
                    lamella.position.y,
                ));

                let image_center = viewport.image_to_screen(Point::new(
                    0.0,
                    0.0,
                ));

                frame.fill(
                    &Path::circle(p,6.0),
                    Color::from_rgba(1.0, 0.0, 0.0, 1.0),
                );

                frame.fill(
                    &Path::circle(image_center,6.0),
                    Color::from_rgba(0.0, 1.0, 0.0, 1.0),
                );

                frame.fill_text( Text {
                    content: lamella.name.clone(),
                    position: Point::new(p.x + 10.0, p.y),
                    color: Color::BLACK,
                    size: 16.0.into(),
                    ..Text::default()
                })
            }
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
    ) -> Self {
        let avail_width = bounds.width - margin;
        let avail_height = bounds.height - margin;

        let scale = (avail_width / img_size.0).min(avail_height / img_size.1);

        let width = img_size.0 * scale;
        let height = img_size.1 * scale;

        let x = (bounds.width - width) / 2.0;
        let y = (bounds.height - height) / 2.0;

        Self {
            x,
            y,
            width,
            height,
            scale,
            rotation,
        }
    }

    fn center(&self) -> Point {
        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    // Image coordinates -> Canvas coordinates
    fn image_to_screen(&self, point: Point) -> Point {
        let center = self.center();

        Point {
            x: center.x + point.x * self.scale,
            y: center.y + point.y * self.scale,
        }
    }

    // Canvas coordinated -> Image coordinates
    fn screen_to_image(&self, point: Point) -> Point {
        let center = self.center();

        let relative = Vector {
            x: point.x - center.x,
            y: point.y - center.y
        };

        let unrotated = rotate_vector(
            relative,
            -self.rotation
        );

        Point {
            x: unrotated.x / self.scale,
            y: unrotated.y / self.scale
        }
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