use quick_xml::de::from_str;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

//=================================== MapsProject.xml parsing ====================================//

#[derive(Deserialize, Debug)]
pub(crate) struct PerseusProject {
    // Get the LayerGroups from PerseusProject. It contains all the layers from Maps.
    #[serde(rename = "LayerGroups")]
    pub(crate) layer_groups: LayerGroups,

    #[serde(rename = "displayName")]
    pub(crate) project_name: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct LayerGroups {
    // Get the list of all LayersGroup in the project. Each contains the data associated to one Maps
    // layer: stitched map, lamellae, collection parameters...
    #[serde(rename = "LayerGroup")]
    pub(crate) grid_group: Vec<GridGroup>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct GridGroup {
    // Get the grid name as well as the layers within the GridLayer: it encompasses both the
    // AnnotationLayer (one per lamella) as the TileLayer (stitched map)
    #[serde(rename = "displayName")]
    pub(crate) grid_name: String,

    #[serde(rename = "Layers")]
    pub(crate) layers: Layers,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Layers {
    // Get the Layers field
    #[serde(rename = "anyType")]
    pub(crate) anytype: Vec<Layer>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Layer {
    // Deserialize the different types of layers
    #[serde(rename = "@type")]
    pub(crate) kind: LayerType,

    #[serde(rename = "StagePosition")]
    pub(crate) stage_position: Option<StagePosition>,

    #[serde(rename = "pixelSize")]
    pub(crate) pixel_size: Option<PixelSize>,

    #[serde(rename = "tilesForSerialization")]
    pub(crate) tiles: Option<TilesForSerialization>,

    #[serde(rename = "RealDisplayName")]
    pub(crate) name: Option<String>,

    #[serde(rename = "Guid")]
    pub(crate) lamella_metadata: String,

    #[serde(rename = "overlapHorizontal")]
    pub(crate) overlap_horizontal: Option<Value>,

    #[serde(rename = "overlapVertical")]
    pub(crate) overlap_vertical: Option<Value>,

    #[serde(rename = "scanResolution")]
    pub(crate) scan_resolution: Option<ScanResolution>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ScanResolution {
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Value {
    #[serde(rename = "_value")]
    pub(crate) value: u32,
}

#[derive(Deserialize, Debug)]
pub(crate) struct TilesForSerialization {
    #[serde(rename = "TileData")]
    pub(crate) tiles: Vec<TileData>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct TileData {
    pub(crate) acquired: bool,
    pub(crate) column: u32,
    pub(crate) row: u32,

    #[serde(rename = "tileImageRecordsList")]
    pub(crate) tile_records: Option<TileImageRecordsList>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct TileImageRecordsList {
    #[serde(rename = "TileImageRecord", default)]
    pub(crate) record: ImageRecord,
}

#[derive(Deserialize, Debug, Default)]
pub(crate) struct ImageRecord {
    pub(crate) filename: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct PixelSize {
    #[serde(rename = "@Value")]
    pub(crate) value: f32,
}

#[derive(Deserialize, Debug)]
pub(crate) struct StagePosition {
    #[serde(rename = "r")]
    pub(crate) r: Option<f32>,

    #[serde(rename = "x")]
    pub(crate) x: f32,

    #[serde(rename = "y")]
    pub(crate) y: f32,
}

#[derive(Deserialize, Debug)]
pub(crate) enum LayerType {
    ImagePyramidLayer,
    TileLayer,
    AnnotationLayer,

    // In case another layer type is present
    #[serde(other)]
    Unknown,
}

//=================================== Lamella metadata parsing ===================================//

#[derive(Deserialize, Debug)]
pub(crate) struct SiteParameters {
    #[serde(rename = "lamellaMechanicalPosition")]
    pub(crate) lamella_position: LamellaAngle,

    #[serde(rename = "lamellaStatus")]
    pub(crate) lamella_status: LamellaStatus,
}

#[derive(Deserialize, Debug)]
pub(crate) struct LamellaAngle {
    #[serde(rename = "AT")]
    pub(crate) angle: Radians,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Radians {
    #[serde(rename = "_x003C_Radians_x003E_k__BackingField")]
    pub(crate) value: Option<f32>,
}

#[derive(Deserialize, Debug, Clone)]
pub enum LamellaStatus {
    Success,
    Failed,
    InProgress,

    // In case another value is present
    #[serde(other)]
    Unknown,
}

//======================================= Pyramid parsing ========================================//

#[derive(Deserialize, Debug)]
pub(crate) struct ImageSet {
    #[serde(rename = "imageset")]
    pub(crate) image_set: ImageParameters,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ImageParameters {
    #[serde(rename = "@width")]
    pub(crate) width: f32,

    #[serde(rename = "@height")]
    pub(crate) height: f32,
}

//======================================== Return struct =========================================//

// TODO collect warnings instead of silencing them
pub struct XmlData {
    pub project_name: String,
    pub grids_data: Vec<GridXML>,
    pub root_path: PathBuf,
}

#[derive(Debug)]
pub struct GridXML {
    pub grid_name: String,
    pub grid_position: Position,
    pub pixel_size: f32,
    pub lamellae: Vec<LamellaXML>,
    pub tiles: Vec<Tile>,
    pub scan_resolution: (u32, u32),
    pub full_size: (f32, f32),
    pub rotation: f32,
    pub overlap: (u32, u32),
}

#[derive(Debug)]
pub struct LamellaXML {
    pub lamella_name: String,
    pub lamella_position: Position,
    pub angle: f32,
    pub lamella_status: LamellaStatus,
}

#[derive(Debug)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug)]
pub struct Tile {
    pub column: u32,
    pub row: u32,
    pub filename: String,
}

//======================================== Implementations =======================================//

impl StagePosition {
    pub(crate) fn get_coord(&self) -> (f32, f32, f32) {
        (self.x, self.y, self.r.unwrap_or(0.0))
    }
}

impl ScanResolution {
    pub(crate) fn get_resolution(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Layer {
    pub(crate) fn get_overlap(&self) -> (u32, u32) {
        match (&self.overlap_horizontal, &self.overlap_vertical) {
            (Some(horizontal), Some(vertical)) => (horizontal.value, vertical.value),
            _ => (0, 0),
        }
    }
}

impl LamellaXML {
    // Cryo.data stores the stage alpha tilt (AT) in radians. It seems to have a 3 degree offset
    // so to calculate it, it is needed to convert it to degrees then add +3 before rounding it.

    pub fn convert_angle(&self) -> u32 {
        const MILLING_ANGLE_OFFSET_DEG: f32 = 3.0;

        (self.angle.to_degrees() + MILLING_ANGLE_OFFSET_DEG).round() as u32
    }
}

//========================================== Functions ===========================================//

pub fn parse_project(path: PathBuf) -> Result<XmlData, Box<dyn std::error::Error>> {
    // Construct path to MapsProject.xml
    let maps_path = path.join("MapsProject.xml");

    // Read XML and parse it

    match fs::read_to_string(&maps_path) {
        Ok(xml_path) => match from_str::<PerseusProject>(&xml_path) {
            Ok(xml) => extract_parsed_data(path, xml),
            Err(e) => {
                println!("Error parsing MapsProject.xml: {}", e);
                Err(Box::from(e))
            }
        },
        Err(e) => {
            println!("Error reading MapsProject.xml: {}", e);
            Err(Box::from(e))
        }
    }
}

pub(crate) fn extract_parsed_data(
    path: PathBuf,
    xml: PerseusProject,
) -> Result<XmlData, Box<dyn std::error::Error>> {
    let mut xml_data = XmlData {
        project_name: xml.project_name,
        grids_data: vec![],
        root_path: path.clone(),
    };

    for grid in xml.layer_groups.grid_group {
        let mut grid_xml = GridXML {
            grid_name: "".to_string(),
            grid_position: Position { x: 0.0, y: 0.0 },
            pixel_size: 0.0,
            tiles: vec![],
            lamellae: vec![],
            scan_resolution: (0, 0),
            full_size: (0.0, 0.0),
            rotation: 0.0,
            overlap: (0, 0),
        };

        grid_xml.grid_name = grid.grid_name;

        // Parse TileLayer (for stitched map) and AnnotationLayer (for lamellae metadata files)
        for layer in grid.layers.anytype {
            match layer.kind {
                LayerType::TileLayer => match parse_tile_layer(&mut grid_xml, &layer) {
                    Ok(_) => {}
                    Err(e) => {
                        println!("Error parsing TileLayer: {}", e);
                        return Err(e);
                    }
                },
                LayerType::AnnotationLayer => {
                    match parse_annotation_layer(&path, &mut grid_xml, &layer) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("Error parsing AnnotationLayer: {}", e);
                            return Err(e);
                        }
                    }
                }
                _ => {}
            }
        }

        // Parse pyramid.xml to get the real image size

        match parse_pyramid(&path, &mut grid_xml) {
            Ok(_) => {}
            Err(e) => {
                println!("Error parsing layer.xml: {}", e)
            }
        }

        xml_data.grids_data.push(grid_xml);
    }

    Ok(xml_data)
}

fn parse_tile_layer(
    grid_xml: &mut GridXML,
    layer: &Layer,
) -> Result<(), Box<dyn std::error::Error>> {
    // Extract stage coordinates of the tileset
    if let Some(stage) = &layer.stage_position {
        let (x, y, r) = stage.get_coord();

        grid_xml.grid_position = Position { x, y };
        grid_xml.rotation = r;
    }

    if let Some(pixel_size) = &layer.pixel_size {
        grid_xml.pixel_size = pixel_size.value;
    }

    if let Some(scan_resolution) = &layer.scan_resolution {
        grid_xml.scan_resolution = scan_resolution.get_resolution()
    }

    grid_xml.overlap = layer.get_overlap();

    if let Some(tile_group) = &layer.tiles {
        for tile in &tile_group.tiles {
            if tile.acquired {
                match &tile.tile_records {
                    Some(tile_records) => grid_xml.tiles.push(Tile {
                        column: tile.column,
                        row: tile.row,
                        filename: tile_records.record.filename.clone(),
                    }),
                    None => {
                        println!("No tile records found: {:?}", tile.tile_records);
                    }
                }
            }
        }
    }

    Ok(())
}

fn parse_annotation_layer(
    path: &Path,
    grid_xml: &mut GridXML,
    layer: &Layer,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut lamella_xml = LamellaXML {
        lamella_name: "".to_string(),
        lamella_position: Position { x: 0.0, y: 0.0 },
        angle: 0.0,
        lamella_status: LamellaStatus::Success,
    };

    if let Some(name) = &layer.name {
        lamella_xml.lamella_name = name.clone();
    }

    if let Some(stage) = &layer.stage_position {
        let (x, y, _) = stage.get_coord();

        lamella_xml.lamella_position = Position { x, y };
    };

    let metadata_path = &path
        .to_path_buf()
        .join("MetaData")
        .join(layer.lamella_metadata.clone())
        .join("Cryo.data");

    match parse_lamella_metadata(metadata_path, &mut lamella_xml) {
        Ok(()) => (),
        Err(e) => println!("Error parsing Lamella.xml: {}", e),
    }

    grid_xml.lamellae.push(lamella_xml);

    Ok(())
}

fn parse_lamella_metadata(
    path: &PathBuf,
    lamella_xml: &mut LamellaXML,
) -> Result<(), Box<dyn std::error::Error>> {
    match fs::read_to_string(path) {
        Ok(xml_path) => match from_str::<SiteParameters>(&xml_path) {
            Ok(xml) => {
                if let Some(angle) = xml.lamella_position.angle.value {
                    lamella_xml.angle = angle;
                };

                lamella_xml.lamella_status = xml.lamella_status;
            }
            Err(e) => {
                println!("Error parsing Lamella.xml: {}", e)
            }
        },
        Err(e) => println!("Error reading Lamella.xml: {}", e),
    }

    Ok(())
}

fn parse_pyramid(path: &Path, grid_xml: &mut GridXML) -> Result<(), Box<dyn std::error::Error>> {
    match get_tileset_path(path, &grid_xml.grid_name) {
        Ok(path) => {
            if let Some(path) = path {
                let path = path.join("T000-Z000-CH0").join("data").join("pyramid.xml");

                match fs::read_to_string(path) {
                    Ok(xml_path) => match from_str::<ImageSet>(&xml_path) {
                        Ok(parsed) => {
                            grid_xml.full_size = (parsed.image_set.width, parsed.image_set.height);
                        }
                        Err(e) => {
                            println!("Error parsing Pyramid.xml: {}", e)
                        }
                    },
                    Err(e) => {
                        println!("Error reading Pyramid.xml: {}", e)
                    }
                }
            }
        }
        Err(e) => println!("Error getting tileset path: {}", e),
    }

    Ok(())
}

pub fn get_tileset_path(
    root: &Path,
    grid: &String,
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    // Getting the path can be a bit tricky as it will be named either 'Tile Set (stitched)' or
    // 'Tile Set ([0-9]) (stitched)'

    let layers_path = root.join("LayersData").join(grid);

    match fs::read_dir(layers_path) {
        Ok(dir) => Ok(dir.filter_map(Result::ok).find_map(|d| {
            let folder = d.file_name();
            let folder = folder.to_string_lossy();

            if folder.starts_with("Tile Set") && folder.ends_with("(stitched)") {
                Some(d.path())
            } else {
                None
            }
        })),
        Err(e) => {
            println!("Error reading layers directory: {}", e);
            Err(Box::from(e))
        }
    }
}
