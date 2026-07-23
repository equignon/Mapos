use std::collections::HashMap;
use std::path::PathBuf;
use serde::Deserialize;
use quick_xml::de::from_str;

//=================================== MapsProject.xml parsing ====================================//

#[derive(Deserialize, Debug)]
struct PerseusProject {
    // Get the LayerGroups from PerseusProject
    #[serde(rename = "LayerGroups")]
    layer_groups: LayerGroups,
}

#[derive(Deserialize, Debug)]
struct LayerGroups {
    // Get the LayerGroup from the LayerGroups tag. It should have one layer_group per grid
    #[serde(rename = "LayerGroup")]
    grid_layers: Vec<LayerGroup>,
}

#[derive(Deserialize, Debug)]
struct LayerGroup {
    // Get the Layer tag from a single LayerGroup
    #[serde(rename = "Layers")]
    layers: Layers,

    // Also get the grid name
    #[serde(rename = "displayName")]
    name: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Layers {
    // From a single layer, get all the anyType tags
    #[serde(rename = "anyType")]
    layers: Vec<AnyType>,
}

#[derive(Deserialize, Debug)]
struct AnyType {
    // First get the type of the anyType tag as an enum
    // TileLayer = tiles for map
    // AnnotationLayer = one per lamella site
    #[serde(rename = "@type")]
    kind: LayerType,

    // Will only be valid for TileLayer, group of TilesData but also includes autofocus area etc...
    #[serde(rename = "tilesForSerialization")]
    tiles_for_serialization: Option<TilesForSerialization>,

    #[serde(rename = "scanResolution")]
    scan_res: Option<ScanRes>,

    #[serde(rename = "overlapHorizontal")]
    overlap_horizontal: Option<HOverlap>,

    #[serde(rename = "overlapVertical")]
    overlap_vertical: Option<VOverlap>,

    #[serde(rename = "RealDisplayName")]
    name: Option<String>,

    #[serde(rename = "metaDataLocation")]
    metadata: String,
}

#[derive(Deserialize, Debug)]
struct ScanRes {
    #[serde(rename = "height")]
    h: u32,
    #[serde(rename = "width")]
    w: u32,
}

#[derive(Deserialize, Debug)]
struct HOverlap {
    #[serde(rename = "_value")]
    overlap: i32
}

#[derive(Deserialize, Debug)]
struct VOverlap {
    #[serde(rename = "_value")]
    overlap: i32
}

#[derive(Deserialize, Debug)]
struct TilesForSerialization {
    // Get all TileData inside a tilesForSerialization
    #[serde(rename = "TileData", default)]
    tiles: Vec<TileData>,
}

#[derive(Deserialize, Debug)]
struct TileData {
    // Get position of the tile (column and row) and if the tile was actually acquired
    acquired: bool,
    column: u32,
    row: u32,

    // Get the tag that include the filename fo the tile
    #[serde(rename = "tileImageRecordsList")]
    records_list: TileImageRecordsList,
}

#[derive(Deserialize, Debug)]
struct TileImageRecordsList {
    // Get the final tag that will contain the tile filename
    #[serde(rename = "TileImageRecord")]
    record: Option<TileImageRecord>,
}

#[derive(Deserialize, Debug)]
struct TileImageRecord {
    filename: String,
}

//====================================== Cryo.data parsing =======================================//

#[derive(Deserialize, Debug)]
struct SiteParameters {
    #[serde(rename = "lamellaMechanicalPosition")]
    lamella_position: LamellaPosition,

    #[serde(rename = "lamellaStatus")]
    lamella_status: LamellaStatus,
}

#[derive(Deserialize, Debug)]
struct LamellaPosition {
    #[serde(rename = "X")]
    x: Position,

    #[serde(rename = "Y")]
    y: Position,

    #[serde(rename = "AT")]
    angle: Angle
}

#[derive(Deserialize, Debug)]
struct Position {
    #[serde(rename = "_x003C_Meters_x003E_k__BackingField")]
    distance: Option<f32>
}

#[derive(Deserialize, Debug)]
struct Angle {
    #[serde(rename = "_x003C_Radians_x003E_k__BackingField")]
    angle_value: Option<f32>
}

//=========================================== Structs ============================================//
pub(crate) struct MapsProject {
    pub tileset: HashMap<String, Vec<Tile>>,
    pub lamellae: HashMap<String, Vec<LamellaSite>>,
}

#[derive(Debug)]
struct LamellaSite {
    x: f32,
    y: f32,
    angle: f32,
    name: String,
    annotation: Option<String>,
    status: LamellaStatus
}

#[derive(Debug)]
pub struct Tile {
    pub col: u32,
    pub row: u32,
    pub height: u32,
    pub width: u32,
    pub vertical_overlap: i32,
    pub horizontal_overlap: i32,
    pub filename: String,
}

//============================================= Enum =============================================//

#[derive(Debug, Deserialize)]
enum LamellaStatus {
    Success,
    Failed,
    InProgress,
}

#[derive(Debug, Deserialize)]
enum LayerType {
    ImagePyramidLayer,
    TileLayer,
    AnnotationLayer,
}

//=========================================== Functions ==========================================//

fn parse_maps(path: &PathBuf) -> (HashMap<String, Vec<(String, String)>>, HashMap<String, Vec<Tile>>) {
    // Parse MapsProject.xml

    // Create variables for value storage
    let mut data_tileset: HashMap<String, Vec<Tile>> = HashMap::new();
    let mut metadata_lamellae: HashMap<String, Vec<(String, String)>> = HashMap::new();

    // Read XML as String and parse using quick-xml and serde
    let xml = std::fs::read_to_string(path).unwrap();
    let tiles: PerseusProject = from_str(&xml).expect("REASON");

    // Retrieve data from XML
    for grid in tiles.layer_groups.grid_layers {
        // Store current grid name
        let grid_name = String::from(grid.name.as_ref().unwrap());
        let mut tiles = Vec::new();
        let mut lamellae = Vec::new();

        // Enter the anyType tags
        for layer in grid.layers.layers {
            // Check the anyType type
            match layer.kind {
                LayerType::TileLayer => {
                    let scan_res = layer.scan_res.as_ref().unwrap();
                    let height = scan_res.h;
                    let width = scan_res.w;

                    let horizontal_overlap = layer.overlap_horizontal.as_ref().unwrap().overlap;
                    let vertical_overlap = layer.overlap_vertical.as_ref().unwrap().overlap;

                    if let Some(tile) = layer.tiles_for_serialization {
                        for tile_data in tile.tiles {
                            if tile_data.acquired {
                                let col = tile_data.column;
                                let row = tile_data.row;

                                if tile_data.records_list.record.is_some() {
                                    let filename = tile_data.records_list.record.unwrap().filename;

                                    tiles.push(Tile {
                                        col,
                                        row,
                                        height,
                                        width,
                                        vertical_overlap,
                                        horizontal_overlap,
                                        filename,
                                    });
                                }
                            }
                        }

                    }
                },
                LayerType::AnnotationLayer => {

                    // Get only the metadata name
                    let metadata = layer.metadata
                        .split("\\")
                        .collect::<Vec<_>>()[1]
                        .to_string();

                    lamellae.push((layer.name.unwrap(), metadata));
                },
                _ => {continue;}
            }
        }
        data_tileset.insert(grid_name.clone(), tiles);
        metadata_lamellae.insert(grid_name.clone(), lamellae);

    }
    (metadata_lamellae, data_tileset)
}

fn parse_lamella_metadata(path: &PathBuf, metadata_lamellae: HashMap<String, Vec<(String, String)>>) -> HashMap<String, Vec<LamellaSite>> {
    // Parse Cryo.data for each lamella

    let mut data_lamellae: HashMap<String, Vec<LamellaSite>> = HashMap::new();

    for grid in metadata_lamellae.keys() {
        let mut lamella_sites: Vec<LamellaSite> = Vec::new();

        for lamella in metadata_lamellae.get(grid).unwrap() {
            // Destruct tuple
            let (lamella_name, metadata) = lamella;

            // Create path to Cryo.data
            let path = path.parent().unwrap().join("MetaData").join(metadata).join("Cryo.data");

            // Parse each Cryo.data file
            let xml = std::fs::read_to_string(path).unwrap();
            let lamella: SiteParameters = from_str(&xml).expect("REASON");

            // Get values to create LamellaSite struct
            let status = lamella.lamella_status;
            let x = lamella.lamella_position.x.distance.unwrap_or(0.0);
            let y = lamella.lamella_position.y.distance.unwrap_or(0.0);
            let angle = lamella.lamella_position.angle.angle_value.unwrap_or(0.0) * 100.0;

            lamella_sites.push(LamellaSite {
                x,
                y,
                angle,
                name: lamella_name.to_string(),
                annotation: None,
                status,
            })
        }

        data_lamellae.insert(grid.to_string(), lamella_sites);
    }
    data_lamellae
}

pub fn parse_project(path: PathBuf) -> MapsProject {

    let (metadata_lamellae, data_tileset) = parse_maps(&path);

    let data_lamellae = parse_lamella_metadata(&path, metadata_lamellae);

    MapsProject {
        tileset: data_tileset,
        lamellae: data_lamellae,
    }
}