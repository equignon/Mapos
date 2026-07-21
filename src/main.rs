mod styles;
mod scripts;

use std::collections::HashMap;
use std::path::PathBuf;
use iced::{Application, Color, Element, Length, Settings, Point, Rectangle};
use iced::widget::{button, canvas, container, Canvas, Container, column, row, combo_box, ComboBox};
use iced::widget::canvas::{Image, Program};
use iced::widget::image as iced_image;
use iced::Radians;
use iced::Task;
use image::RgbaImage;
use crate::styles::containers;

//======================================= Application state ======================================//
struct Mapos {
    project_folder: PathBuf,
    grid_maps: HashMap<String, RgbaImage>,
    grids: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,
    sites: HashMap<Site, String>,
}

//===================================== Application messages =====================================//

#[derive(Clone)]
enum Message {
    LoadProject,
    DeleteProject,
    AddMap(HashMap<String, RgbaImage>),
    GridSelected(String),
    ResizeImage,
    RotateImage,
    AddLamellaSite,
    DeleteLamellaSite,
}

//======================================== Canvas strucs =========================================//
struct ImageCanvas {
    handle: Option<iced_image::Handle>,
    annotated_sites: Option<HashMap<Site, String>>,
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
            frame.draw_image(Rectangle {
                x: 0.0,
                y: 0.0,
                width: 400.0,
                height: 400.0,
            }, Image {
                handle: handle.clone(),
                filter_method: Default::default(),
                rotation: Radians(0.0),
                border_radius: Default::default(),
                opacity: 1.0,
                snap: false,
            });
        }

        vec!{frame.into_geometry()}
    }
}

//======================================== Application GUI =======================================//

impl Mapos {
    fn new() -> Self {
        let keys: Vec<String> = Vec::new();

        Self {
            project_folder: PathBuf::new(),
            grid_maps: HashMap::new(),
            grids: combo_box::State::new(keys),
            selected_grid: None,
            handle: None,
            sites: HashMap::new(),
        }
    }

    fn update(&mut self, message: Message) -> Task <Message> {
        match message {
            Message::LoadProject => {
                if let Some(msg) = scripts::functions::load_project() {
                    Task::done(msg)
                } else {
                    Task::none()
                }
            },
            Message::AddMap(grid_maps) => {
                self.grid_maps = grid_maps;

                let keys: Vec<String> = self.grid_maps.keys().cloned().collect();

                self.grids = combo_box::State::new(keys);
                //self.project_folder = path.clone();
                //self.handle = Some(iced_image::Handle::from_path(path));
                Task::none()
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

        let toolbar = container(row![load_image, delete_image, grid_select].spacing(10)).style(|_| containers::toolbar());

        /*--------------------------------------- Canvas -----------------------------------------*/
        let canvas = Canvas::new(ImageCanvas {
            handle: self.handle.clone(),
            annotated_sites: None,
        })
        .width(Length::Fill)
        .height(Length::Fill);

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
