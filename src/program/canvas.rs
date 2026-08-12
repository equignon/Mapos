use std::collections::{BTreeMap};
use iced::{Color, Point, Rectangle, Size, Vector};
use iced::advanced::image::{Handle};
use iced::widget::canvas;
use iced::widget::canvas::{Path, Program, Stroke, Text};
use iced_graphics::geometry::Style;
use crate::Message;
use crate::project::maps::{LamellaSite, LamellaStatus};

//======================================== Canvas structs ========================================//
pub(crate) struct ImageCanvas<'a> {
    handle: Option<&'a Handle>,
    image_size: (f32, f32),
    rotation: f32,
    flipped: bool,
}

pub(crate) struct OverlayCanvas<'a> {
    lamellae: Option<&'a Vec<LamellaSite>>,
    image_size: (f32, f32),
    rotation: f32,
    flipped: bool,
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

//========================================= Constructors =========================================//

impl<'a> ImageCanvas<'a> {
    pub(crate) fn new(
        handle: Option<&'a Handle>,
        image_size: (f32, f32),
        rotation: f32,
        flipped: bool,
    ) -> Self {
        Self {
            handle,
            image_size,
            rotation,
            flipped
        }
    }
}

impl<'a> OverlayCanvas<'a> {
    pub(crate) fn new(
        lamellae: Option<&'a Vec<LamellaSite>>,
        image_size: (f32, f32),
        rotation: f32,
        flipped: bool,
    ) -> Self {
        Self {
            lamellae,
            image_size,
            rotation,
            flipped,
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
                self.flipped,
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
            self.flipped,
        );

        if let Some(lamellae) = self.lamellae {
            for lamella in lamellae {
                let p = viewport.image_to_screen(Point::new(
                    -lamella.position.x,
                    lamella.position.y,
                ));

                match lamella.status {
                    LamellaStatus::Success | LamellaStatus::InProgress => {
                        frame.stroke(
                            &Path::circle(p,8.0),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            }
                        );

                        frame.stroke(
                            &Path::line(
                                Point::new(p.x - 8.0, p.y),
                                Point::new(p.x + 8.0, p.y),
                            ),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            }
                        );

                        frame.stroke(
                            &Path::line(
                                Point::new(p.x, p.y - 8.0),
                                Point::new(p.x, p.y + 8.0),
                            ),
                            Stroke {
                                width: 2.0,
                                style: Style::from(lamella.color.unwrap_or(Color::BLACK)),
                                ..Default::default()
                            }
                        );

                        self.draw_lamella_label(&mut frame, lamella, p)
                    },
                    _ => {},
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

        let scaled = Vector { x: point.x * self.scale, y: point.y * self.scale };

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
    fn draw_legend(&self, frame: &mut canvas::Frame, lamellae:&Vec<LamellaSite>) {
        let color_palette = lamellae
            .iter()
            .filter(|l|
                matches!(l.status, LamellaStatus::Success | LamellaStatus::InProgress)
            )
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
        frame.fill_text( Text {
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