use std::path::PathBuf;
use image::{image_dimensions, GenericImage, ImageBuffer, RgbaImage};
use crate::project::{maps, MapsData};
use crate::project::xml::{get_tileset_path, LamellaXML, XmlData};
use super::maps::{GridData, LamellaSite, LamellaStatus, Position};

#[derive(Debug)]
struct ImageFile {
    path: PathBuf,
    coords: (u32, u32),
}

pub fn create_map(maps: &mut MapsData, xml_data: &XmlData) -> Result<(), Box<dyn std::error::Error>> {
    // Common values for all grids in project
    let project_name = &xml_data.project_name;
    let root = &xml_data.root_path;

    // Generate per grid data
    for grid_data in &xml_data.grids_data {
        let grid_name = format!("{} - {}", project_name, grid_data.grid_name);

        let (map_size, stitched_map) = stitch_map(root, &grid_data.grid_name)?;

        let lamellae = create_lamella_sites(
            &grid_data.pixel_size,
            &grid_data.grid_position,
            &AffineTransform::identity(),
            &grid_data.lamellae,
            &map_size,
            &grid_data.real_size,
        )?;

        maps.add_grid(grid_name, GridData::new(grid_data.grid_name.clone(), stitched_map, map_size, lamellae))
    }

    Ok(())
}

fn stitch_map(root: &PathBuf, grid: &String) -> Result<((f32, f32), RgbaImage), Box<dyn std::error::Error>> {
    // Get the path to the correct tile set

    let tileset_path = get_tileset_path(root, grid)?
        .join("T000-Z000-CH0")
        .join("data")
        .join("l_1");

    //---------- Create the list of images to be stitched as well as their coordinates

    let mut img_list: Vec<ImageFile> = Vec::new();

    for folder in tileset_path.read_dir()? {
        let folder = folder?;
        let mut row = 0;

        for file in folder.path().read_dir()? {
            // Extract column index from folder path

            let col = folder
                .path()
                .components()
                .filter_map(|c| c.as_os_str().to_str())
                .find_map(|p| p.strip_prefix("c_"))
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap();

            img_list.push(ImageFile { path: file?.path(), coords: (col, row) });

            row += 1;
        }
    };

    //---------- Stitch images

    // Calculate stitched image dimension
    let (width, height) = image_dimensions(&img_list[0].path)?;

    let max_col = img_list.iter().map(|v| v.coords.0 + 1).max().unwrap();
    let max_row = img_list.iter().map(|v| v.coords.1 + 1).max().unwrap();

    let img_width = width * max_col;
    let img_height = height * max_row;

    let mut stitched_map: RgbaImage = ImageBuffer::new(img_width, img_height);

    for tile in img_list {
        let img = image::open(tile.path)?;

        let x = tile.coords.0 * width;
        let y = tile.coords.1 * height;

        stitched_map.copy_from(&img, x, y)?;
    };

    Ok(((img_width as f32, img_height as f32), stitched_map))
}




#[derive(Debug, Clone, Copy)]
pub struct AffineTransform {
    pub m11: f64,
    pub m12: f64,
    pub m21: f64,
    pub m22: f64,
    pub offset_x: f64, // meters
    pub offset_y: f64, // meters
}

impl AffineTransform {
    pub fn identity() -> Self {
        Self { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, offset_x: 0.0, offset_y: 0.0 }
    }

    // Apply to a point given in meters (stage-space), returns meters.
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let xp = x * self.m11 + y * self.m21 + self.offset_x;
        let yp = x * self.m12 + y * self.m22 + self.offset_y;
        (xp, yp)
    }
}








fn create_lamella_sites(
    pixel_size: &f32,
    grid_position: &Position,
    stitch_transform: &AffineTransform,
    lamella_xml: &Vec<LamellaXML>,
    stitched_map_size: &(f32, f32),
    real_size: &(f32, f32),
) -> Result<Vec<LamellaSite>, Box<dyn std::error::Error>> {
    let mut lamellae: Vec<LamellaSite> = Vec::new();

    let mut name = Vec::new();
    let mut xval = Vec::new();
    let mut yval = Vec::new();

    for lamella in lamella_xml {
        // Calculate relative position to the center of the image

        let x_relative = 0.00358 - lamella.lamella_position.x;
        let y_relative = 0.00212 - lamella.lamella_position.y;

        name.push(lamella.lamella_name.clone());
        xval.push(lamella.lamella_position.x);
        yval.push(lamella.lamella_position.y);

        let (mut dx_corr, mut dy_corr) = stitch_transform.apply(x_relative as f64, y_relative as f64);

        // Convert from meters to pixels

        dx_corr = dx_corr / (*pixel_size as f64);
        dy_corr = dy_corr / (*pixel_size as f64);

        // Account for image scaling between original image size and stitched map

        let scale_x = real_size.0 / stitched_map_size.0;
        let scale_y = real_size.1 / stitched_map_size.1;

        dx_corr = dx_corr / scale_x as f64;
        dy_corr = dy_corr / scale_y as f64;

        lamellae.push(LamellaSite::new(
            lamella.lamella_name.clone(),
            Position::new(dx_corr as f32, dy_corr as f32),
            lamella.angle,
            lamella.lamella_status.clone(),
            None,
        ))
    }

/*    println!("{:?}", name);
    println!("{:?}", xval);
    println!("{:?}", yval);
    println!("{:?}", grid_position);*/

    Ok(lamellae)
}