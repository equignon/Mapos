mod messages;
mod program;
mod project;
mod styles;
mod update;
mod view;

use crate::project::MapsData;
use iced::Vector;
use iced::widget::combo_box;
use iced::widget::image as iced_image;
use messages::Message;

//======================================= Application state ======================================//
struct MaposApp {
    app_maps: MapsData,

    grids: combo_box::State<String>,
    selected_grid: Option<String>,
    handle: Option<iced_image::Handle>,

    img_size: (f32, f32),
    rotation: f32,
    flipped_grid: bool,
    flipped_lamellae: bool,
    zoom: f32,
    pan: Vector,
}

//======================================== Application GUI =======================================//

impl MaposApp {
    fn new() -> Self {
        Self {
            app_maps: MapsData::new(),
            grids: combo_box::State::new(Vec::new()),
            selected_grid: None,
            handle: None,
            img_size: (0.0, 0.0),
            rotation: 0.0,
            flipped_grid: false,
            flipped_lamellae: false,
            zoom: 1.0,
            pan: Vector::new(0.0, 0.0),
        }
    }
}

impl Default for MaposApp {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> iced::Result {
    iced::application(MaposApp::default, MaposApp::update, MaposApp::view)
        .title("Mapos")
        .run()
}
