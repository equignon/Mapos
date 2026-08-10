use std::fs;
use std::io::{Error, ErrorKind};
use std::path::PathBuf;
use serde::Deserialize;
use quick_xml::de::from_str;

//=================================== MapsProject.xml parsing ====================================//

#[derive(Deserialize, Debug)]
struct PerseusProject {
    // Get the LayerGroups from PerseusProject. It contains all the layers from Maps.
    #[serde(rename = "LayerGroups")]
    layer_groups: LayerGroups,

    #[serde(rename = "displayName")]
    project_name: String,
}

#[derive(Deserialize, Debug)]
struct LayerGroups {
    // Get the list of all LayersGroup in the project. Each contains the data associated to one Maps
    // layer: stitched map, lamellae, collection parameters...
    #[serde(rename = "LayerGroup")]
    grid_group: Vec<GridGroup>,
}

#[derive(Deserialize, Debug)]
struct GridGroup {
    // Get the grid name as well as the layers within the GridLayer: it encompasses both the
    // AnnotationLayer (one per lamella) as the TileLayer (stitched map)
    #[serde(rename = "displayName")]
    grid_name: String,

    #[serde(rename = "Layers")]
    layers: Layers,
}

#[derive(Deserialize, Debug)]
struct Layers {
    // Get the Layers field
    #[serde(rename = "anyType")]
    anytype: Vec<Layer>,
}

#[derive(Deserialize, Debug)]
struct Layer {
    // Deserialize the different types of layers
    #[serde(rename = "@type")]
    kind: LayerType,

    #[serde(rename = "StagePosition")]
    stage_position: Option<StagePosition>,

    #[serde(rename = "pixelSize")]
    pixel_size: Option<PixelSize>,

    #[serde(rename = "tilesForSerialization")]
    tiles: Option<TilesForSerialization>,

    #[serde(rename = "RealDisplayName")]
    name: Option<String>,

    #[serde(rename = "Guid")]
    lamella_metadata: String,

    #[serde(rename = "overlapHorizontal")]
    overlap_horizontal: Option<Value>,

    #[serde(rename = "overlapVertical")]
    overlap_vertical: Option<Value>,

    #[serde(rename = "scanResolution")]
    scan_resolution: Option<ScanResolution>,
}

#[derive(Deserialize, Debug)]
struct ScanResolution {
    width: u32,
    height: u32,
}

#[derive(Deserialize, Debug)]
struct Value {
    #[serde(rename = "_value")]
    value: u32,
}

#[derive(Deserialize, Debug)]
struct TilesForSerialization {
    #[serde(rename = "TileData")]
    tiles: Vec<TileData>,
}

#[derive(Deserialize, Debug)]
struct TileData {
    acquired: bool,
    column: u32,
    row: u32,

    #[serde(rename = "tileImageRecordsList")]
    tile_records: Option<TileImageRecordsList>
}

#[derive(Deserialize, Debug)]
struct TileImageRecordsList {
    #[serde(rename = "TileImageRecord", default)]
    record: ImageRecord
}

#[derive(Deserialize, Debug, Default)]
struct ImageRecord {
    filename: String,
}

#[derive(Deserialize, Debug)]
struct PixelSize {
    #[serde(rename = "@Value")]
    value: f32,
}

#[derive(Deserialize, Debug)]
struct StagePosition {
    #[serde(rename = "r")]
    r: Option<f32>,

    #[serde(rename = "x")]
    x: f32,

    #[serde(rename = "y")]
    y: f32,
}

#[derive(Deserialize, Debug)]
enum LayerType {
    ImagePyramidLayer,
    TileLayer,
    AnnotationLayer,
}

//=================================== Lamella metadata parsing ===================================//

#[derive(Deserialize, Debug)]
struct SiteParameters {
    #[serde(rename = "lamellaMechanicalPosition")]
    lamella_position: LamellaAngle,

    #[serde(rename = "lamellaStatus")]
    lamella_status: LamellaStatus,
}

#[derive(Deserialize, Debug)]
struct LamellaAngle {
    #[serde(rename = "AT")]
    angle: Radians
}

#[derive(Deserialize, Debug)]
struct Radians {
    #[serde(rename = "_x003C_Radians_x003E_k__BackingField")]
    value: Option<f32>,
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
struct ImageSet {
    #[serde(rename = "imageset")]
    image_set: ImageParameters,
}

#[derive(Deserialize, Debug)]
struct ImageParameters {
    #[serde(rename = "@width")]
    width: f32,

    #[serde(rename = "@height")]
    height: f32,
}

//======================================== Return struct =========================================//

pub struct XmlData {
    pub project_name: String,
    pub grids_data: Vec<GridXML>,
    pub root_path: PathBuf,
}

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
pub struct Tile {
    pub column: u32,
    pub row: u32,
    pub filename: String,
}

//========================================== Functions ===========================================//

pub fn parse_project(path: PathBuf) -> Result<XmlData, Box<dyn std::error::Error>> {
    // Construct path to MapsProject.xml
    let maps_path = path.join("MapsProject.xml");

    let mut xml_data = XmlData {
        project_name: "".parse()?,
        grids_data: Vec::new(),
        root_path: path.clone(),
    };

    // Read XML and parse it

    let xml = fs::read_to_string(maps_path)?;

    let parsed: PerseusProject = from_str(&xml)?;

    xml_data.project_name = parsed.project_name;

    // Extract data
    for grid in parsed.layer_groups.grid_group {
        let grid_name = grid.grid_name;
        let mut pixel_size = 0.0;
        let mut grid_position = Position {x: 0.0, y: 0.0 };
        let mut tiles: Vec<Tile> = Vec::new();
        let mut lamellae: Vec<LamellaXML> = Vec::new();
        let mut rotation: f32 = 0.0;
        let mut scan_resolution: (u32, u32) = (0, 0);
        let mut overlap: (u32, u32) = (0, 0);

        // Parse TileLayer (for stitched map) and AnnotationLayer (for lamellae metadata files)
        for layer in grid.layers.anytype {
            match layer.kind {
                LayerType::TileLayer => {
                    if layer.pixel_size.is_some() {
                        pixel_size = layer.pixel_size.unwrap().value;
                    }

                    let x = layer.stage_position.as_ref().unwrap().x;
                    let y = layer.stage_position.as_ref().unwrap().y;

                    scan_resolution = (layer.scan_resolution.as_ref().unwrap().width, layer.scan_resolution.as_ref().unwrap().height);

                    overlap = (layer.overlap_horizontal.as_ref().unwrap().value, layer.overlap_vertical.as_ref().unwrap().value);

                    if layer.stage_position.as_ref().unwrap().r.is_some() {
                        rotation = layer.stage_position.as_ref().unwrap().r.unwrap();
                    }

                    grid_position = Position { x, y };

                    for tile_data in layer.tiles.unwrap().tiles {
                        if tile_data.acquired {
                            tiles.push(Tile {
                                column: tile_data.column,
                                row: tile_data.row,
                                filename: tile_data.tile_records.unwrap().record.filename,
                            })
                        }
                    }
                },
                LayerType::AnnotationLayer => {
                    let position = Position {
                        x: layer.stage_position.as_ref().unwrap().x,
                        y: layer.stage_position.as_ref().unwrap().y,
                    };

                    if layer.stage_position.as_ref().unwrap().r.is_some() {
                        rotation = layer.stage_position.as_ref().unwrap().r.unwrap();
                    }

                    let metadata_path = &path.clone()
                        .join("MetaData")
                        .join(layer.lamella_metadata.clone())
                        .join("Cryo.data");

                    match parse_annotation_layer(metadata_path, layer, position) {
                        Ok(lamella) => lamellae.push(lamella),
                        Err(_) => continue,
                    }
                },
                LayerType::ImagePyramidLayer => {
                    continue
                }
            }
        }

        // Parse pyramid.xml to get the real image size
        let full_size = parse_pyramid(&path, &grid_name)?;

        xml_data.grids_data.push(GridXML {
            grid_name,
            grid_position,
            pixel_size,
            lamellae,
            tiles,
            scan_resolution,
            full_size,
            rotation,
            overlap,
        });
    }
    Ok(xml_data)
}

fn parse_annotation_layer(metadata_path: &PathBuf, layer: Layer, position: Position) -> Result<LamellaXML, Box<dyn std::error::Error>>  {
    let lamella_name = layer.name.unwrap();

    let xml = fs::read_to_string(metadata_path)?;
    let parsed: SiteParameters = from_str(&xml)?;

    let angle = parsed.lamella_position.angle.value.unwrap_or(0.0);

    let lamella_status = parsed.lamella_status;

    let lamella = LamellaXML {
        lamella_name,
        lamella_position: position,
        angle,
        lamella_status,
    };
    
    Ok(lamella)
}

fn parse_pyramid(root: &PathBuf, grid: &String) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    // Get path to pyramid.xml

    let path = get_tileset_path(root, grid)?.join("T000-Z000-CH0").join("data").join("pyramid.xml");

    let xml = fs::read_to_string(path)?;

    // Parse file to get the original dimensions of the image

    let parsed: ImageSet = from_str(&xml)?;

    Ok((parsed.image_set.width, parsed.image_set.height))
}

pub fn get_tileset_path(root: &PathBuf, grid: &String) -> Result<PathBuf, Box<dyn std::error::Error>> {
    // Getting the path can be a bit tricky as it will be named either 'Tile Set (stitched)' or
    // 'Tile Set ([0-9]) (stitched)'

    let layers_path = root.join("LayersData").join(grid);

    fs::read_dir(layers_path)?.filter_map(Result::ok).find_map(|d| {
        let folder = d.file_name();
        let folder = folder.to_string_lossy();

        if folder.starts_with("Tile Set") && folder.ends_with("(stitched)") {
            Some(d.path())
        } else {
            None
        }
    }).ok_or_else(|| {
        Error::new(ErrorKind::NotFound, "Could not find tileset path").into()
    })
}