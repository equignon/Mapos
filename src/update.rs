use iced::Task;
use iced::widget::combo_box;
use image::imageops;
use iced::widget::image as iced_image;
use crate::MaposApp;
use crate::messages::Message;
use crate::project::MapsData;

impl MaposApp {
    pub fn update(&mut self, message: Message) -> Task <Message> {
        match message {
            Message::LoadProject => self.load_project(),
            Message::GridSelected(name) => self.selected_grid(name),
            Message::ChangeMap => self.change_map(),
            Message::FlipMap => self.flip_map(),
            Message::RotationChanged(rotation) => self.change_rotation(rotation),
            _ => Task::none(),
        }
    }

    fn load_project(&mut self) -> Task<Message> {
        // Load project when clicking on corresponding button

        // Get data from XML files
        let xml_data = MapsData::load_project().expect("Error during project loading");

        // Generate maps

        if xml_data.is_some() {
            self.app_maps.add_project(xml_data.unwrap()).expect("Error during project creation");

            // Update the app state

            let keys: Vec<String> = self.app_maps.maps.keys().cloned().collect();
            self.grids = combo_box::State::new(keys);

            Task::none()
        } else {
            Task::none()
        }
    }

    fn selected_grid(&mut self, name: String) -> Task<Message> {
        // Change selected grid if value changes

        if self.selected_grid.is_some() && self.selected_grid.as_ref().unwrap() == &name {
            Task::none()
        } else {
            self.selected_grid = Some(name);

            Task::done(Message::ChangeMap)
        }
    }

    fn change_map(&mut self) -> Task<Message> {
        // Update the displayed map
        let key = self.selected_grid.as_ref().unwrap();

        let grid = self.app_maps.maps.get(key).unwrap();

        self.img_size = (grid.map_size.0, grid.map_size.1);

        self.handle = Some(iced_image::Handle::from_rgba(
            grid.map_size.0 as u32,
            grid.map_size.1 as u32,
            grid.stitched_map.clone().into_raw()
        ));

        Task::none()
    }

    fn flip_map(&mut self) -> Task<Message> {
        // Flip both map and lamella sites on the X axis
        if self.selected_grid.is_some() {
            let key = self.selected_grid.as_ref().unwrap();
            let map = self.app_maps.maps.get_mut(key).unwrap();

            imageops::flip_horizontal_in_place(&mut map.stitched_map);

            for lamella in map.lamellae.iter_mut() {
                lamella.position.x *= -1.0;
            }

            // Track the flipped status of the canvas to use the right rotation for lamella positioning
            if self.flipped {
                self.flipped = false;
            } else {
                self.flipped = true;
            }

            Task::done(Message::ChangeMap)
        } else {
            Task::none()
        }
    }

    fn change_rotation(&mut self, rotation: f32) -> Task<Message> {
        // Update the rotation
        self.rotation = rotation;
        Task::none()
    }
}