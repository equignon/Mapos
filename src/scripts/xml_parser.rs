use std::collections::HashMap;
use std::path::PathBuf;
use iced::exit;
use serde::Deserialize;
use quick_xml::de::from_str;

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

    // TODO add for AnnotationLayer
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
    column: i32,
    row: i32,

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

struct LamellaSite {
    x: i32,
    y: i32,
    angle: i32,
    name: String,
    annotation: Option<String>,
    status: LamellaStatus
}

#[derive(Debug)]
struct Tile {
    col: i32,
    row: i32,
    filename: String,
}

enum LamellaStatus {
    Success,
    Failed,
}

#[derive(Debug, Deserialize)]
enum LayerType {
    ImagePyramidLayer,
    TileLayer,
    AnnotationLayer,
}

pub fn parse_xml(path: PathBuf) {
    // Read XML as String
    let xml = std::fs::read_to_string(path).unwrap();

    // Parse XML using serde
    let tiles: PerseusProject = from_str(&xml).expect("REASON");

    // Structure: <grid_name, <>>
    let mut data_tileset: HashMap<String, Vec<Tile>> = HashMap::new();
    let mut data_lamellae: HashMap<String, Vec<LamellaSite>> = HashMap::new();

    // Retrieve data from XML
    for grid in tiles.layer_groups.grid_layers {
        // Store current grid name
        let grid_name = String::from(grid.name.as_ref().unwrap());
        let mut tiles = Vec::new();

        // Enter the anyType tags
        for layer in grid.layers.layers {
            // Check the anyType type
            match layer.kind {
                LayerType::TileLayer => {
                    for tile in layer.tiles_for_serialization {
                        for tile_data in tile.tiles {
                            if tile_data.acquired {
                                let col = tile_data.column;
                                let row = tile_data.row;

                                if tile_data.records_list.record.is_some() {
                                    let filename = tile_data.records_list.record.unwrap().filename;

                                    tiles.push(Tile {
                                        col,
                                        row,
                                        filename,
                                    });
                                }
                            }
                        }

                    }
                },
                LayerType::AnnotationLayer => {
                    //TODO
                },
                _ => {continue;}
            }
        }
        data_tileset.insert(grid_name.clone(), tiles);
    }
    println!("{:#?}", data_tileset);
}