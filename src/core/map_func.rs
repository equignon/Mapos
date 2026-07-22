use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use image::{imageops, DynamicImage, GenericImage, GenericImageView, ImageBuffer, RgbaImage};
use crate::core::xml_parser::Tile;

pub(crate) fn stitch_maps(folder: PathBuf, data_tileset: HashMap<String, Vec<Tile>>) -> ((f32, f32), HashMap<String, RgbaImage>) {
    // Create a variable as Tile Set folder name changes over grids
    let mut grid_maps: HashMap<String, RgbaImage> = HashMap::new();

    let mut map_size: (f32, f32) = (0.0, 0.0);

    let scale = 5;

    for (grid, tileset) in data_tileset.iter() {
        // Create path to the actual tiles
        let grid_directory = folder.join("LayersData").join(grid);

        let tileset_path = get_tileset_folder(&grid_directory).unwrap();

        // Determine the stitched map size
        let max_row = tileset.iter().map(|t| t.row).max().unwrap();
        let max_col = tileset.iter().map(|t| t.col).max().unwrap();

        let tile_width = tileset[0].width;
        let tile_height = tileset[0].height + 500;

        let overlap_x = (tile_width as f32 * 0.1) as u32;
        let overlap_y = (tile_height as f32 * 0.1) as u32;

        let step_x = tile_width - overlap_x;
        let step_y = tile_height - overlap_y;

        map_size = (tile_width as f32, tile_height as f32);

        let canvas_width = (tile_width + max_col * step_x) / scale;
        let canvas_height = (tile_height + max_row * step_y) / scale;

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
                    (tile.height + 500) / scale,
                    imageops::FilterType::Nearest,
                ));
            }

            let x = (tile.col * step_x) / scale;
            let y = (tile.row * step_y) / scale;

            stitched_map.copy_from(&tile_img, x, y).expect("Error processing tile");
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

            // Handle the names being either "Tile Set" or "Tile Set ([0-9])"
            if name == "Tile Set" || (name.starts_with("Tile Set") && name.ends_with(")")) {
                Some(e.path())
            } else {
                None
            }
        })
}