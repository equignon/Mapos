use iced::{Color, Point, Rectangle, Vector};
use iced::advanced::image::{Handle};
use iced::widget::canvas;
use iced::widget::canvas::{Path, Program, Text};
use crate::Message;
use crate::project::maps::{LamellaSite};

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

                frame.fill(
                    &Path::circle(p,6.0),
                    lamella.color.unwrap_or(Color::BLACK),
                );

                frame.fill_text( Text {
                    content: lamella.name.clone(),
                    position: Point::new(p.x + 10.0, p.y - 8.0),
                    color: lamella.color.unwrap_or(Color::BLACK),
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
        // Get the center of the image

        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    // Image coordinates -> Canvas coordinates
    fn image_to_screen(&self, point: Point) -> Point {
        let center = self.center();

        let scaled = Vector { x: point.x * self.scale, y: point.y * self.scale };

        // Stitched image is built with a rotation of 0 degree but all data within a Maps project
        // are stored with a rotation of -5 degrees. Thus, it needs to be taken in account when placing
        // lamella sites.
        let rotated = rotate_vector(scaled, (self.rotation + 5.0).to_radians());

        Point {
            x: center.x + rotated.x,
            y: center.y + rotated.y,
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