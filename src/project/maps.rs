use std::collections::HashMap;
use std::string::ParseError;
use image::RgbaImage;
use rfd::FileDialog;
use crate::project::xml::parse_project;

pub struct MapsData {
    maps: Vec<GridData>,
}

struct GridData {
    name: String,
    stitched_map: RgbaImage,
    map_size: (f32, f32),
    lamellae: Vec<LamellaSite>,
}

struct LamellaSite {
    name: String,
    position: Position,
    angle: f32,
    status: LamellaStatus,
    annotation: Option<String>
}

struct Position {
    x: f32,
    y: f32,
}

enum LamellaStatus {
    Success,
    Failed,
    InProgress
}

impl MapsData {
    pub fn load_project() -> Result<(), Box<dyn std::error::Error>> {
        let folder = FileDialog::new().set_directory(".").pick_folder();

        if folder.is_some() {
            match parse_project(folder.unwrap()) {
                Ok(xml_data) => {},
                Err(e) => {eprintln!("Could not load project: {e}")}
            }
        }

        Ok(())
    }
}