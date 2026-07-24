mod styles;
mod core;
mod project;
mod program;
mod messages;
mod update;
mod view;

use std::collections::HashMap;
use iced::{Size};
use iced::widget::{combo_box};
use iced::widget::canvas::{Program};
use iced::widget::image as iced_image;
use image::{RgbaImage};
use crate::messages::Message;

//======================================= Application state ======================================//
struct MaposApp {
    grid_maps: HashMap<String, RgbaImage>,
    grids: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,
    sites: HashMap<Size, String>,
    img_size: (f32, f32),
    rotation: f32,
}

//====================================== Application structs =====================================//

struct UiState {
    grid_list: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,
    rotation: f32,
}

//======================================== Application GUI =======================================//

impl MaposApp {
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
}

impl Default for MaposApp {
    fn default() -> Self {Self::new()}
}

fn main() -> iced::Result {
    iced::application(MaposApp::default, MaposApp::update, MaposApp::view).run()
}
