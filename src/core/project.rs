use crate::core::map_func;
use crate::core::xml_parser::parse_project;
use crate::Message;
use rfd::FileDialog;
use std::path::PathBuf;
use crate::core::map_func::{stitch_maps};

fn check_project_struct(folder: &PathBuf) -> Option<PathBuf> {
    // Function that checks if required files are present. Pretty basic for now
    // TODO: add more checks

    let file = folder.join("MapsProject.xml");

    if file.exists() {
        Some(folder.join("MapsProject.xml"))
    } else {
        None
    }
}

pub(crate) fn load_project() -> Option<Message> {
    // Load Maps project folder
    let folder = FileDialog::new()
        .set_directory(".")
        .pick_folder()?;

    // Check if the directory contains the MapsProject.xml file
    let xml_path = check_project_struct(&folder)?;

    // XML parsing using quick-xml
    let maps_project = parse_project(xml_path);

    // Stitch project
    let grid_maps = stitch_maps(folder, maps_project.tileset);

    Some(Message::AddMap(grid_maps))
}