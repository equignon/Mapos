use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use image::{imageops, GenericImage, ImageBuffer, RgbaImage};
use crate::core::xml_parser::Tile;

pub(crate) fn stitch_maps(folder: PathBuf, data_tileset: HashMap<String, Vec<Tile>>) -> ((f32, f32), HashMap<String, RgbaImage>) {
    // Create a variable as Tile Set folder name changes over grids
    let mut grid_maps: HashMap<String, RgbaImage> = HashMap::new();

    let map_size: (f32, f32) = (4048.0, 4048.0);

    let scale = 1;

    for (grid, tileset) in data_tileset.iter() {
        let mut images: Vec<(u32, u32, PathBuf)> = Vec::new();

        // Create path to the actual tiles
        let grid_directory = folder.join("LayersData").join(grid);
        let tileset_path = get_tileset_folder(&grid_directory).unwrap();
        let tileset_path = tileset_path.join("T000-Z000-CH0").join("data").join("l_1");

        // Build the list of paths and positions of the tiles
        for entry in tileset_path.read_dir().unwrap() {
            let mut row = 0;
            for file in entry.unwrap().path().read_dir().unwrap() {
                let col = file
                    .as_ref()
                    .unwrap()
                    .path()
                    .components()
                    .filter_map(|c| c.as_os_str().to_str())
                    .find_map(|p| p.strip_prefix("c_"))
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap();

                let tile = (col, row, file.unwrap().path());

                images.push(tile);

                row += 1;
            }
        }

        // Stitch images

        // TODO make it rely on actual data
        let mut stitched_map: RgbaImage = ImageBuffer::new(4048, 4048);

        for img in images.iter() {

            let tile_img = image::open(img.2.clone()).unwrap();

            let x = (img.0 + 1) * 1024;
            let y = (img.1 + 1) * 1024;

            stitched_map.copy_from(&tile_img, x, y).expect("Error processing tile");
        }

        if scale != 1 {
            imageops::resize(
                &stitched_map,
                stitched_map.width() / scale,
                stitched_map.height() / scale,
                imageops::FilterType::Triangle);
        }

        grid_maps.insert(grid.to_string(), stitched_map);
    }
    (map_size, grid_maps)
}


fn get_tileset_folder(grid_directory: &PathBuf) -> Option<PathBuf> {
    // Build the correct tileset folder

    fs::read_dir(grid_directory)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();

            if name.starts_with("Tile Set") && name.ends_with("(stitched)") {
                Some(e.path())
            } else {
                None
            }
        })
}