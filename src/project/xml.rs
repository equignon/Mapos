use std::path::PathBuf;
use serde::Deserialize;
use quick_xml::de::from_str;

//=================================== MapsProject.xml parsing ====================================//

#[derive(Deserialize, Debug)]
struct PerseusProject {
    // Get the LayerGroups from PerseusProject. It contains all the layers from Maps.
    #[serde(rename = "LayerGroups")]
    layer_groups: LayerGroups,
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

    #[serde(rename = "@Value")]
    pixel_size: Option<f32>,

    #[serde(rename = "RealDisplayName")]
    lamella_name: Option<String>,

    #[serde(rename = "metaDataLocation")]
    lamella_metadata: Option<String>,
}

#[derive(Deserialize, Debug)]
struct StagePosition {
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


//======================================== Return struct =========================================//

pub struct XmlData {
    grids_data: Vec<GridXML>
}

struct GridXML {
    grid_name: String,
    grid_position: Position,
    pixel_size: f32,
    lamellae: Vec<LamellaXML>,
}

struct LamellaXML {
    lamella_name: String,
    lamella_position: Position,
    angle: f32,
}

struct Position {
    x: f32,
    y: f32,
}

//========================================== Functions ===========================================//

pub fn parse_project(path: PathBuf) -> Result<XmlData, Box<dyn std::error::Error>> {
    // Construct path to MapsProject.xml
    let maps_path = path.join("MapsProject.xml");

    let mut xml_data = XmlData {
        grids_data: Vec::new(),
    };

    // Read XML and parse it
    let xml = std::fs::read_to_string(maps_path)?;
    let parsed: PerseusProject = from_str(&xml)?;

    // Extract data
    for grid in parsed.layer_groups.grid_group {
        let grid_name = grid.grid_name;
        let mut pixel_size = 0.0;
        let mut grid_position = Position {x: 0.0, y: 0.0 };
        let mut lamellae: Vec<LamellaXML> = Vec::new();

        for layer in grid.layers.anytype {
            match layer.kind {
                LayerType::TileLayer => { (pixel_size, grid_position) = parse_tile_layer(layer)? },
                LayerType::AnnotationLayer => {
                    let lamella = parse_annotation_layer(layer)?;
                    lamellae.push(lamella)
                },
                LayerType::ImagePyramidLayer => { continue }
            }
        }

        xml_data.grids_data.push(GridXML {
            grid_name,
            grid_position,
            pixel_size,
            lamellae,
        });
    }


    Ok(xml_data)
}

fn parse_tile_layer(layer: Layer) -> Result<(f32, Position), Box<dyn std::error::Error>> {
    let x = layer.stage_position.as_ref().unwrap().x;
    let y = layer.stage_position.as_ref().unwrap().y;

    let pixel_size = layer.pixel_size.unwrap();

    let pos = Position { x, y };

    Ok((pixel_size, pos))
}

fn parse_annotation_layer(layer: Layer) -> Result<LamellaXML, Box<dyn std::error::Error>>  {
    let lamella_name = layer.lamella_name.unwrap();
    
    let x = layer.stage_position.as_ref().unwrap().x;
    let y = layer.stage_position.as_ref().unwrap().y;
    let lamella_position = Position { x, y };
    
    let lamella_metadata = layer.lamella_metadata.unwrap();
    
    
    let angle = 0.0;
    
    let lamella = LamellaXML {
        lamella_name,
        lamella_position,
        angle,
    };
    
    Ok(lamella)
}