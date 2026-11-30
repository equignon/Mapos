use crate::MaposApp;
use crate::messages::Message;
use crate::project::MapsData;
use iced::widget::combo_box;
use iced::widget::image as iced_image;
use iced::{Task, Vector};
use image::imageops;

impl MaposApp {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::LoadProject => self.load_project(),
            Message::DeleteGrid => self.delete_grid(),
            Message::GridSelected(name) => self.selected_grid(name),
            Message::ChangeMap => self.change_map(),
            Message::FlipMap => self.flip_map(),
            Message::FlipLamellae => self.flip_lamellae(),
            Message::RotationChanged(rotation) => self.change_rotation(rotation),
            Message::ZoomChanged { factor, pan_delta } => self.change_zoom(factor, pan_delta),
            Message::PanChanged(pan) => self.change_pan(pan),
            Message::ResetView => self.reset_view(),
        }
    }

    fn load_project(&mut self) -> Task<Message> {
        // Load project when clicking on corresponding button

        match MapsData::load_project() {
            Ok(Some(xml_data)) => {
                match self.app_maps.add_project(xml_data) {
                    Ok(()) => {
                        // Update combo-box state
                        let mut keys: Vec<String> = self.app_maps.maps.keys().cloned().collect();
                        keys.sort();
                        self.grids = combo_box::State::new(keys);
                    }
                    Err(e) => {
                        println!("Error adding project {:?}", e);
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                println!("Error during project loading: {:?}", e);
            }
        };

        Task::none()
    }

    fn delete_grid(&mut self) -> Task<Message> {
        // Delete current grid from dataset

        if let Some(grid) = self.selected_grid.take() {
            self.app_maps.delete_grid(&grid);

            let mut keys: Vec<String> = self.app_maps.maps.keys().cloned().collect();
            keys.sort();
            self.grids = combo_box::State::new(keys);
        }

        Task::done(Message::ChangeMap)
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

        let Some(key) = self.selected_grid.as_ref() else {
            self.handle = None;
            self.img_size = (0.0, 0.0);
            return Task::none();
        };

        let Some(grid) = self.app_maps.maps.get(key) else {
            self.handle = None;
            self.img_size = (0.0, 0.0);
            return Task::none();
        };

        self.img_size = (grid.map_size.0, grid.map_size.1);

        self.handle = Some(iced_image::Handle::from_rgba(
            grid.map_size.0 as u32,
            grid.map_size.1 as u32,
            grid.stitched_map.clone().into_raw(),
        ));

        Task::none()
    }

    fn flip_map(&mut self) -> Task<Message> {
        // Flip both map and lamella sites on the X axis

        if let Some(key) = self.selected_grid.as_ref() {
            let map = self.app_maps.maps.get_mut(key);

            if let Some(grid) = map {
                imageops::flip_horizontal_in_place(&mut grid.stitched_map);

                for lamella in grid.lamellae.iter_mut() {
                    lamella.position.x *= -1.0;
                }

                self.flipped_grid = !self.flipped_grid;

                return Task::done(Message::ChangeMap);
            }
        }

        Task::none()
    }

    fn flip_lamellae(&mut self) -> Task<Message> {
        // Flip lamellae positions if for instance the map is made with a 180 scan rotation

        if let Some(key) = self.selected_grid.as_ref() {
            let map = self.app_maps.maps.get_mut(key);

            if let Some(grid) = map {
                for lamella in grid.lamellae.iter_mut() {
                    lamella.position.x *= -1.0;
                    lamella.position.y *= -1.0;
                }

                self.flipped_lamellae = !self.flipped_lamellae;

                return Task::done(Message::ChangeMap);
            }
        }

        Task::none()
    }

    fn change_rotation(&mut self, rotation: f32) -> Task<Message> {
        // Update the rotation
        self.rotation = rotation;
        Task::none()
    }

    fn change_zoom(&mut self, factor: f32, pan_delta: iced::Vector) -> Task<Message> {
        self.zoom = (self.zoom * factor).clamp(0.1, 50.0);
        self.pan += pan_delta;

        Task::none()
    }

    fn change_pan(&mut self, pan: iced::Vector) -> Task<Message> {
        self.pan += pan;

        Task::none()
    }

    fn reset_view(&mut self) -> Task<Message> {
        self.zoom = 1.0;
        self.pan = Vector::new(0.0, 0.0);
        self.rotation = 0.0;

        if let Some(key) = self.selected_grid.as_ref() {
            if let Some(grid) = self.app_maps.maps.get_mut(key) {
                if self.flipped_grid {
                    imageops::flip_horizontal_in_place(&mut grid.stitched_map);

                    for lamella in grid.lamellae.iter_mut() {
                        lamella.position.x *= -1.0;
                    }
                }

                if self.flipped_lamellae {
                    for lamella in grid.lamellae.iter_mut() {
                        lamella.position.x *= -1.0;
                        lamella.position.y *= -1.0;
                    }
                }
            }
        }

        self.flipped_grid = false;
        self.flipped_lamellae = false;

        Task::done(Message::ChangeMap)
    }
}
