mod messages;
mod program;
mod project;
mod styles;
mod update;
mod view;

use crate::project::MapsData;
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
    flipped: bool,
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
            flipped: false,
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
