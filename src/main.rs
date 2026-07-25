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
use messages::Message;
use crate::project::maps::LamellaSite;
use crate::project::MapsData;

//======================================= Application state ======================================//
struct MaposApp {
    app_maps: MapsData,

    grids: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,
    
    grid_maps: HashMap<String, RgbaImage>,
    
    
    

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
            app_maps: MapsData::new(),
            grid_maps: HashMap::new(),
            grids: combo_box::State::new(keys),
            selected_grid: None,
            handle: None,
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
