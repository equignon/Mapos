use crate::Message;
use crate::scripts::xml_parser::{parse_xml, Tile};
use std::fs;
use std::collections::HashMap;
use std::path::PathBuf;
use image::{imageops, DynamicImage, GenericImage, ImageBuffer, RgbaImage};
use rfd::FileDialog;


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

fn stitch_maps(folder: PathBuf, data_tileset: HashMap<String, Vec<Tile>>) -> ((f32, f32), HashMap<String, RgbaImage>) {
    // Create a variable as Tile Set folder name changes over grids
    let mut grid_maps: HashMap<String, RgbaImage> = HashMap::new();

    let mut map_size: (f32, f32) = (0.0, 0.0);

    let scale = 1;

    for (grid, tileset) in data_tileset.iter() {
        // Create path to the actual tiles
        let grid_directory = folder.join("LayersData").join(grid);

        let tileset_path = get_tileset_folder(&grid_directory).unwrap();

        // Determine the stitched map size
        let max_row = tileset.iter().map(|t| t.row).max().unwrap();
        let max_col = tileset.iter().map(|t| t.col).max().unwrap();

        let tile_width = tileset[0].width;
        let tile_height = tileset[0].height;

        map_size = (tile_width as f32, tile_height as f32);

        let canvas_width = ((max_col + 1) * tile_width) / scale;
        let canvas_height = ((max_row + 1) * tile_height) / scale;

        // Create an empty RgbaImage
        let mut stitched_map: RgbaImage = ImageBuffer::new(canvas_width, canvas_height);

        // For each tile: load the .tif, determine its position inside the stitched image and add it
        for tile in tileset.iter() {
            let img_path = &tileset_path.join(tile.filename.clone());

            let mut tile_img = image::open(img_path).unwrap();

            if scale != 1 {
                tile_img = DynamicImage::from(imageops::resize(
                    &tile_img,
                    tile.width / scale,
                    tile.height / scale,
                    imageops::FilterType::Nearest,
                ));
            }

            let x = (tile.col * tile.width) / scale;
            let y = (tile.row * tile.height) / scale;

            stitched_map.copy_from(&tile_img, x, y).expect("Error processing tile");
        }

        grid_maps.insert(grid.to_string(), stitched_map);
    }
    (map_size, grid_maps)
}

fn get_tileset_folder(grid_directory: &PathBuf) -> Option<PathBuf> {
    fs::read_dir(grid_directory)
        .ok()?
        .filter_map(Result::ok)
    .find_map(|e| {
        let name = e.file_name();
        let name = name.to_string_lossy();

        if name == "Tile Set" || (name.starts_with("Tile Set") && name.ends_with(")")) {
            Some(e.path())
        } else {
            None
        }
    })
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