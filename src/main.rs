mod styles;
mod scripts;

use std::collections::HashMap;
use iced::{Application, Color, Element, Length, Settings, Point};
use iced::widget::{button, canvas, container, Canvas, Container, column, row};
use image::DynamicImage;
use iced::widget::canvas::Program;
use crate::styles::containers;

// Define core struct using a hashmap with:
//      maps: HashMap<usize, DynamicImage>: tab id and associated stitched image
//      sites: HashMap<usize, HashMap<Point, String>>: tab id and associated lamella sites and annotations
struct Mapos {
    maps: DynamicImage,
    sites: HashMap<Site, String>,
}

// Iced app messages

#[derive(Clone)]
enum Message {
    LoadProject,
    DeleteProject,
    ResizeImage,
    RotateImage,
    AddLamellaSite,
    DeleteLamellaSite,
}

// Canvas struct
struct ImageCanvas<'a> {
    stitched_map: &'a DynamicImage,
    annotated_sites: &'a HashMap<Site, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Site {
    x: i32,
    y: i32,
}

impl<'a> Program<Message> for ImageCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        vec!{frame.into_geometry()}
    }
}

impl Mapos {
    fn new() -> Self {
        Self {
            maps: DynamicImage::new_luma8(256, 256),
            sites: HashMap::new(),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::LoadProject => { scripts::functions::load_project(); },
            Message::DeleteProject => {},
            Message::ResizeImage => {},
            Message::RotateImage => {},
            Message::AddLamellaSite => {},
            Message::DeleteLamellaSite => {},
        }
    }

    fn view(&self) -> Element<'_, Message> {
        /*--------------------------------------- Toolbar ----------------------------------------*/

        let load_image = button("Load").on_press(Message::LoadProject);
        let delete_image = button("Delete").on_press(Message::DeleteProject);

        let toolbar = container(row![load_image, delete_image].spacing(10)).style(|_| containers::toolbar());

        // Canvas
        let canvas = Canvas::new(ImageCanvas {
            stitched_map: &self.maps,
            annotated_sites: &self.sites,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        let canvas_container = container(canvas)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| containers::canvas());

        column![toolbar, canvas_container].padding(10).spacing(10).height(Length::Fill).into()
    }
}

impl Default for Mapos {
    fn default() -> Self {Self::new()}
}

fn main() -> iced::Result {
    iced::application(Mapos::default, Mapos::update, Mapos::view).run()
}
