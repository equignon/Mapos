mod styles;
mod core;
mod maps;
mod parser;

use std::collections::HashMap;
use iced::{Color, Element, Length, Point, Rectangle, Size, Vector};
use iced::Background::Color as OtherColor;
use iced::widget::{button, canvas, container, Canvas, column, row, combo_box, ComboBox, stack};
use iced::widget::canvas::{Image, Path, Program};
use iced::widget::image as iced_image;
use iced::Radians;
use iced::Task;
use image::{imageops, RgbaImage, ImageFormat};
use crate::styles::containers;

//======================================= Application state ======================================//
struct Mapos {
    grid_maps: HashMap<String, RgbaImage>,
    grids: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,
    sites: HashMap<Site, String>,
    img_size: (f32, f32),
    rotation: f32,
}

//===================================== Application messages =====================================//

#[derive(Clone)]
enum Message {
    LoadProject,
    DeleteProject,
    AddMap(((f32,f32), HashMap<String, RgbaImage>)),
    GridSelected(String),
    ChangeMap,
    FlipMap,
}

//======================================== Canvas structs =========================================//
struct ImageCanvas {
    handle: Option<iced_image::Handle>,
    annotated_sites: Option<HashMap<Site, String>>,
    img_size: (f32, f32),
    rotation: f32,
}

struct OverlayCanvas {
    img_size: (f32, f32),
    rotation: f32,
    point: Point,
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
struct Site {
    x: i32,
    y: i32,
}

//======================================== Canvas program ========================================//

impl<'a> Program<Message> for ImageCanvas {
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

        if let Some(handle) = &self.handle {
            let viewport = Viewport::fit(
                bounds,
                self.img_size,
                20.0,
                self.rotation,
            );

            frame.with_save(|frame| {
                let center = Point::new(
                    viewport.x + viewport.width / 2.0,
                    viewport.y + viewport.height / 2.0,
                );

                frame.translate(Vector::new(center.x, center.y));
                frame.rotate(Radians(self.rotation));
                frame.translate(Vector::new(-center.x, -center.y));

                frame.draw_image(Rectangle {
                    x: viewport.x,
                    y: viewport.y,
                    width: viewport.width,
                    height: viewport.height,
                }, Image {
                     handle: handle.clone(),
                     filter_method: Default::default(),
                     rotation: Radians(0.0),
                     border_radius: Default::default(),
                     opacity: 1.0,
                     snap: false,
                 });
            });
        }
        vec!{frame.into_geometry()}
    }
}

impl Program<Message> for OverlayCanvas {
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
            self.img_size,
            20.0,
            self.rotation,
        );

        let p = viewport.image_to_screen(self.point);

        frame.fill(
            &Path::circle(p, 6.0),
            Color::from_rgba(1.0, 0.0, 0.0, 1.0),
        );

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
        let scaled = Vector {
            x: point.x * self.scale,
            y: point.y * self.scale,
        };

        let center = self.center();

        let rotated = rotate_vector(
            scaled,
            self.rotation,
        );

        Point {
            x: center.x + rotated.x,
            y: center.y + rotated.y,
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

//======================================== Application GUI =======================================//

impl Mapos {
    fn new() -> Self {
        let keys: Vec<String> = Vec::new();

        Self {
            grid_maps: HashMap::new(),
            grids: combo_box::State::new(keys),
            selected_grid: None,
            handle: None,
            sites: HashMap::new(),
            img_size: (0.0, 0.0),
            rotation: 0.0,
        }
    }

    fn update(&mut self, message: Message) -> Task <Message> {
        match message {
            Message::LoadProject => {
                // Load project when clicking on corresponding button

                if let Some(msg) = core::project::load_project() {
                    Task::done(msg)
                } else {
                    Task::none()
                }
            },
            Message::AddMap(grid_maps) => {
                // Update the state with the new grid maps and update the combobox

                (self.img_size, self.grid_maps) = grid_maps;

                let keys: Vec<String> = self.grid_maps.keys().cloned().collect();

                self.grids = combo_box::State::new(keys);

                Task::none()
            },
            Message::GridSelected(name) => {
                // Change selected grid if value changes

                if self.selected_grid.is_some() && self.selected_grid.as_ref().unwrap() == &name {
                    Task::none()
                } else {
                    self.selected_grid = Some(name);

                    Task::done(Message::ChangeMap)
                }
            },
            Message::ChangeMap => {
                // Update the displayed map
                let key = self.selected_grid.as_ref().unwrap();

                let grid_map = self.grid_maps.get(key).unwrap();

                self.handle = Some(iced_image::Handle::from_rgba(
                    grid_map.width(),
                    grid_map.height(),
                    grid_map.clone().into_raw()
                ));

                Task::none()
            },
            Message::FlipMap => {
                let key = self.selected_grid.as_ref().unwrap();
                let map = self.grid_maps.get_mut(key).unwrap();

                imageops::flip_horizontal_in_place(map);

                Task::done(Message::ChangeMap)
            }
            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        /*--------------------------------------- Toolbar ----------------------------------------*/

        let load_image = button("Load").on_press(Message::LoadProject);
        let delete_image = button("Delete").on_press(Message::DeleteProject);
        let grid_select = ComboBox::new(
            &self.grids,
            "Select grid...",
            self.selected_grid.as_ref(),
            Message::GridSelected,
        );
        let flip_map = button("Flip").on_press(Message::FlipMap);

        let toolbar = container(
            row![load_image, delete_image, grid_select, flip_map].spacing(10)
        ).style(|_| containers::toolbar());

        /*--------------------------------------- Canvas -----------------------------------------*/
        let image = Canvas::new(ImageCanvas {
            handle: self.handle.clone(),
            annotated_sites: None,
            img_size: self.img_size,
            rotation: self.rotation,
        }).width(Length::Fill).height(Length::Fill);

        let canvas = if self.handle.is_some() {
            let overlay = Canvas::new(OverlayCanvas {
                img_size: self.img_size,
                rotation: self.rotation,
                point: Point::new(-104.3, -124.24),
            }).width(Length::Fill).height(Length::Fill);

            stack![image, overlay]
        } else {
            stack![image]
        };

        let canvas_container = container(canvas)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| containers::canvas());

        /*--------------------------------------- Layout -----------------------------------------*/

        column![toolbar, canvas_container].padding(10).spacing(10).height(Length::Fill).into()
    }
}

impl Default for Mapos {
    fn default() -> Self {Self::new()}
}

fn main() -> iced::Result {
    iced::application(Mapos::default, Mapos::update, Mapos::view).run()
}
