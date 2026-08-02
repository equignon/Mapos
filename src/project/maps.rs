// maps.rs

use std::collections::HashMap;
use image::RgbaImage;
use rfd::FileDialog;
use crate::project::tileset::create_map;
pub(crate) use crate::project::xml::{parse_project, XmlData, Position, LamellaStatus};

//======================================= MapsData structs =======================================//

#[derive(Default)]
pub struct MapsData {
    // Structure: <'project + grid name', 'grid data: name, map and lamella + values for drawing map'>
    pub(crate) maps: HashMap<String, GridData>,
}

#[derive(Default)]
pub(crate) struct GridData {
    pub name: String,
    pub stitched_map: RgbaImage,
    pub map_size: (f32, f32),
    pub lamellae: Vec<LamellaSite>,
}

pub(crate) struct LamellaSite {
    pub name: String,
    pub position: Position,
    pub angle: f32,
    pub status: LamellaStatus,
    pub annotation: Option<String>
}

//========================================= Constructors =========================================//

impl MapsData {
    pub(crate) fn add_grid(&mut self, key: String, grid: GridData) {
        self.maps.insert(key, grid);
    }
}

impl GridData {
    pub(crate) fn new(
        name: String,
        stitched_map: RgbaImage,
        map_size: (f32, f32),
        lamellae: Vec<LamellaSite>,
    ) -> Self {
        Self {
            name,
            stitched_map,
            map_size,
            lamellae,
        }
    }
}

impl LamellaSite {
    pub(crate) fn new(
        name: String,
        position: Position,
        angle: f32,
        status: LamellaStatus,
        annotation: Option<String>,
    ) -> Self { Self {
        name,
        position,
        angle,
        status,
        annotation,
        }
    }
}

impl Position {
    pub(crate) fn new(
        x: f32,
        y: f32,
    ) -> Self {
        Self { x, y }
    }
}

//======================================== Implementations =======================================//

impl MapsData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_project() -> Result<Option<XmlData>, Box<dyn std::error::Error>> {
        match FileDialog::new().set_directory(".").pick_folder() {
            Some(folder) => Ok(Some(parse_project(folder)?)),
            None => Ok(None),
        }
    }

    pub fn add_project(&mut self, xml_data: XmlData) -> Result<(), Box<dyn std::error::Error>> {
        create_map(self, &xml_data)
    }

    pub fn delete_project(&mut self, project: String) -> Result<(), Box<dyn std::error::Error>> {

        Ok(())
    }
}