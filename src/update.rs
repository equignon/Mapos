use iced::Task;
use iced::widget::combo_box;
use image::imageops;
use iced::widget::image as iced_image;
use crate::core::project as legacy_project;
use crate::MaposApp;
use crate::messages::Message;
use crate::project::MapsData;

impl MaposApp {
    pub(crate) fn update(&mut self, message: Message) -> Task <Message> {
        match message {
            Message::LoadProject => {
                // Load project when clicking on corresponding button

                MapsData::load_project().expect("Error");

                std::process::exit(1);
                
                if let Some(msg) = legacy_project::load_project() {
                    Task::done(msg)
                } else {
                    Task::none()
                }
            },
            Message::AddMap(grid_maps) => {
                // Update the state with the new grid project and update the combobox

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
}