use super::maps::{GridData, LamellaSite, Position};
use crate::project::MapsData;
use crate::project::xml::{LamellaStatus, LamellaXML, Tile, XmlData};
use iced::Color;
use image::{ImageBuffer, RgbaImage, imageops};
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

pub fn create_map(
    maps: &mut MapsData,
    xml_data: &XmlData,
) -> Result<(), Box<dyn std::error::Error>> {
    // Common values for all grids in project
    let project_name = &xml_data.project_name;
    let root = &xml_data.root_path;

    // Generate per grid data
    for grid_data in &xml_data.grids_data {
        let grid_name = format!("{} - {}", project_name, grid_data.grid_name);

        let (map_size, stitched_map) = stitch_map(
            root,
            &grid_data.grid_name,
            &grid_data.tiles,
            &grid_data.scan_resolution,
            &grid_data.overlap,
        )?;

        let lamellae = create_lamella_sites(
            &grid_data.pixel_size,
            &grid_data.grid_position,
            &grid_data.lamellae,
            &map_size,
            &grid_data.full_size,
            &grid_data.rotation,
        )?;

        maps.add_grid(grid_name, GridData::new(stitched_map, map_size, lamellae))
    }
    Ok(())
}

fn stitch_map(
    root: &Path,
    grid_name: &String,
    tiles: &Vec<Tile>,
    scan_resolution: &(u32, u32),
    overlap: &(u32, u32),
) -> Result<((f32, f32), RgbaImage), Box<dyn std::error::Error>> {
    // Get the path to the correct tile set

    if let Some(tileset_dir) = get_tileset_folder(&root.join("LayersData").join(grid_name)) {
        // Determine stitched map structure

        if tiles.is_empty() {
            return Err(format!("No tiles found for {}", grid_name).into());
        }

        let max_row = tiles.iter().map(|t| t.row).max().unwrap();
        let max_col = tiles.iter().map(|t| t.column).max().unwrap();

        let tile_width = scan_resolution.0 as f32;
        let tile_height = scan_resolution.1 as f32;

        let overlap_x = tile_width * (overlap.0 as f32 / 100.0);
        let overlap_y = tile_height * (overlap.1 as f32 / 100.0);

        let step_x = tile_width - overlap_x;
        let step_y = tile_height - overlap_y;

        // Scale down dimensions

        // Of note: if the final image is too big, it will introduce graphic glitch when rotation it.
        // Keeping max size of 2048*2048 seems to be reliable.
        let canvas_width_full = tile_width + max_col as f32 * step_x;
        let canvas_height_full = tile_height + max_row as f32 * step_y;

        let scale_x = (canvas_width_full / 2048.0).ceil();
        let scale_y = (canvas_height_full / 2048.0).ceil();

        let scale = scale_x.max(scale_y).max(1.0);

        let tile_height_scaled = (tile_height / scale) as u32;
        let tile_width_scaled = (tile_width / scale) as u32;

        let step_x_scaled = step_x / scale;
        let step_y_scaled = step_y / scale;

        let canvas_width = (tile_width_scaled as f32 + max_col as f32 * step_x_scaled) as u32;
        let canvas_height = (tile_height_scaled as f32 + max_row as f32 * step_y_scaled) as u32;

        // Use multithreading to decode and downsize the different tiles

        let placed_tiles: Vec<(u32, u32, RgbaImage)> = tiles
            .par_iter()
            .filter_map(|tile| {
                let tile_path = tileset_dir.join(&tile.filename);
                match image::open(&tile_path) {
                    Ok(img) => {
                        let img = img.to_rgba8();
                        let img = imageops::resize(
                            &img,
                            tile_width_scaled,
                            tile_height_scaled,
                            imageops::FilterType::Triangle,
                        );
                        let x = (tile.column as f32 * step_x_scaled) as u32;
                        let y = (tile.row as f32 * step_y_scaled) as u32;
                        Some((x, y, img))
                    }
                    Err(e) => {
                        println!("Error: {} while loading image: {}", e, tile_path.display());
                        None
                    }
                }
            })
            .collect();

        let mut stitched_map: RgbaImage = ImageBuffer::new(canvas_width, canvas_height);

        for (x, y, img) in &placed_tiles {
            imageops::replace(&mut stitched_map, img, *x as i64, *y as i64);
        }

        let map_size = (canvas_width as f32, canvas_height as f32);

        Ok((map_size, stitched_map))
    } else {
        println!("No tiles found for {}", grid_name);
        Ok(((0.0, 0.0), Default::default()))
    }
}

pub(crate) fn get_tileset_folder(grid_directory: &PathBuf) -> Option<PathBuf> {
    // Build the correct tileset folder

    fs::read_dir(grid_directory)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|e| {
            // Iterate over folders within LayersData/*grid_name*

            let name = e.file_name();
            let name = name.to_string_lossy();

            // Handle the names being either "Tile Set" or "Tile Set ([0-9])"
            // Check if either "Tile Set" for the first layer or "Tile Set (" for the other ones
            let is_tile_set = name == "Tile Set" || name.starts_with("Tile Set (");

            // Check if it is the (stitched) folder
            let is_stitched = name.contains("(stitched)");

            (is_tile_set && !is_stitched).then(|| e.path())
        })
}

pub(crate) fn create_lamella_sites(
    pixel_size: &f32,
    grid_position: &Position,
    lamella_xml: &Vec<LamellaXML>,
    stitched_map_size: &(f32, f32),
    real_size: &(f32, f32),
    rotation: &f32,
) -> Result<Vec<LamellaSite>, Box<dyn std::error::Error>> {
    let mut lamellae: Vec<LamellaSite> = Vec::new();

    let theta = rotation.to_radians();
    let (sin_t, cos_t) = theta.sin_cos();

    let angle_palette = angle_palette(lamella_xml)?;

    for lamella in lamella_xml {
        // Determine lamella milling angle

        let angle = lamella.convert_angle();

        let color = angle_palette.get(&angle).copied();

        // Calculate relative position to the center of the image

        let l_x = lamella.lamella_position.x * cos_t - lamella.lamella_position.y * sin_t;
        let l_y = lamella.lamella_position.x * sin_t + lamella.lamella_position.y * cos_t;

        let g_x = grid_position.x * cos_t - grid_position.y * sin_t;
        let g_y = grid_position.x * sin_t + grid_position.y * cos_t;

        let mut x_relative = g_x - l_x;
        let mut y_relative = g_y - l_y;

        // Convert from meters to pixels

        if *pixel_size <= 0.0 {
            return Err(format!("Invalid pixel size {}", pixel_size).into());
        }

        x_relative /= pixel_size;
        y_relative /= pixel_size;

        // Account for image scaling between original image size and stitched map

        let scale_x = real_size.0 / stitched_map_size.0;
        let scale_y = real_size.1 / stitched_map_size.1;

        x_relative /= scale_x;
        y_relative /= scale_y;

        lamellae.push(LamellaSite::new(
            lamella.lamella_name.clone(),
            Position::new(x_relative, y_relative),
            color,
            angle as f32,
            lamella.lamella_status.clone(),
        ))
    }
    Ok(lamellae)
}

pub(crate) fn angle_palette(
    xml: &[LamellaXML],
) -> Result<HashMap<u32, Color>, Box<dyn std::error::Error>> {
    let mut angle_palette: HashMap<u32, Color> = HashMap::new();

    let premade = [
        Color::from_rgb8(0, 128, 255),
        Color::from_rgb8(127, 0, 255),
        Color::from_rgb8(255, 0, 255),
        Color::from_rgb8(255, 0, 0),
        Color::from_rgb8(255, 255, 0),
        Color::from_rgb8(0, 255, 0),
    ];

    let angles = xml
        .iter()
        .filter(|l| {
            matches!(
                l.lamella_status,
                LamellaStatus::Success | LamellaStatus::InProgress
            )
        })
        .map(|l| l.convert_angle())
        .collect::<BTreeSet<_>>();

    // Assign one color from a premade palette to each angle if less than 7 different angles are present.
    // Else it generates random colors
    if angles.len() <= 6 {
        for (i, angle) in angles.into_iter().enumerate() {
            angle_palette.insert(angle, premade[i]);
        }
    } else {
        for angle in angles {
            angle_palette.insert(
                angle,
                Color::from_rgb8(
                    rand::random_range(0..=255),
                    rand::random_range(0..=255),
                    rand::random_range(0..=255),
                ),
            );
        }
    }

    Ok(angle_palette)
}
