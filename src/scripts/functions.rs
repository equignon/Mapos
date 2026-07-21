use std::collections::HashMap;
use std::hash::Hash;
use std::path::PathBuf;
use image::{GenericImage, ImageBuffer, RgbaImage};
use crate::Message;
use rfd::FileDialog;
use crate::scripts::xml_parser::{parse_xml, Tile};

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

fn stitch_maps(folder: PathBuf, data_tileset: HashMap<String, Vec<Tile>>) -> HashMap<String, RgbaImage> {
    // Create a variable as Tile Set folder name changes over grids
    let mut iteration: u32 = 1;

    let mut grid_maps: HashMap<String, RgbaImage> = HashMap::new();

    for (grid, tileset) in data_tileset.iter() {
        // Create path to the actual tiles
        let tileset_path = if iteration == 1 {
            folder
                .join("LayersData")
                .join(grid.to_string())
                .join("Tile Set")
        } else {
            folder
                .join("LayersData")
                .join(grid.to_string())
                .join(format!("Tile Set ({})", iteration))
        };

        // Determine the stitched map size
        let max_row = tileset.iter().map(|t| t.row).max().unwrap();
        let max_col = tileset.iter().map(|t| t.col).max().unwrap();

        let tile_width = tileset[0].width;
        let tile_height = tileset[0].height;

        let canvas_width = (max_col + 1) * tile_width;
        let canvas_height = (max_row + 1) * tile_height;

        // Create an empty RgbaImage
        let mut stitched_map: RgbaImage = ImageBuffer::new(canvas_width as u32, canvas_height as u32);

        // For each tile: load the .tif, determine its position inside the stitched image and add it
        for tile in tileset.iter() {
            let img_path = &tileset_path.join(tile.filename.to_string());
            let tile_img = image::open(img_path).unwrap();

            let x = tile.col * tile.width;
            let y = tile.row * tile.height;

            stitched_map.copy_from(&tile_img.to_rgba8(), x as u32, y as u32).expect("Error processing tile");
        }

        iteration += 1;

        grid_maps.insert(grid.to_string(), stitched_map);
    }
    grid_maps
}

pub(crate) fn load_project() -> Option<Message> {
    // Load Maps project folder
    let folder = FileDialog::new()
        .set_directory(".")
        .pick_folder()?;

    // Check if the directory contains the MapsProject.xml file
    let xml_path = check_project_struct(&folder)?;

    // XML parsing using quick-xml
    let data_tileset = parse_xml(xml_path);

    // Stitch maps
    let grid_maps = stitch_maps(folder, data_tileset);

    Some(Message::AddMap(grid_maps))
}