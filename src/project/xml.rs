use quick_xml::de::from_str;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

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
    tile_records: Option<TileImageRecordsList>,
}

#[derive(Deserialize, Debug)]
struct TileImageRecordsList {
    #[serde(rename = "TileImageRecord", default)]
    record: ImageRecord,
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

    // In case another layer type is present
    #[serde(other)]
    Unknown,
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
    angle: Radians,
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
    fn get_coord(&self) -> (f32, f32, f32) {
        (self.x, self.y, self.r.unwrap_or(0.0))
    }
}

impl ScanResolution {
    fn get_resolution(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Layer {
    fn get_overlap(&self) -> (u32, u32) {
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

fn extract_parsed_data(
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

#[cfg(test)]
mod tests {
    use super::*;

    // Inline copies of real Maps XML shapes
    const SITE_PARAMETERS_XML: &str = r#"<SiteParameters><lamellaMechanicalPosition><AT><_x003C_Radians_x003E_k__BackingField>0.10472</_x003C_Radians_x003E_k__BackingField></AT></lamellaMechanicalPosition><lamellaStatus>Success</lamellaStatus></SiteParameters>"#;

    const IMAGESET_XML: &str = r#"<ImageSet><imageset width="4096" height="3072"/></ImageSet>"#;

    const MINIMAL_PROJECT_XML: &str = r#"<PerseusProject><LayerGroups><LayerGroup><displayName>grid1</displayName><Layers><anyType i:type="TileLayer"><Guid>tile-layer-guid</Guid><StagePosition><r>5.0</r><x>1.0</x><y>2.0</y></StagePosition><pixelSize Value="1.5e-9"/><scanResolution><width>2048</width><height>2048</height></scanResolution><overlapHorizontal><_value>10</_value></overlapHorizontal><overlapVertical><_value>20</_value></overlapVertical><tilesForSerialization><TileData><acquired>true</acquired><column>1</column><row>2</row><tileImageRecordsList><TileImageRecord><filename>tile_001_002.tif</filename></TileImageRecord></tileImageRecordsList></TileData><TileData><acquired>false</acquired><column>0</column><row>0</row></TileData></tilesForSerialization></anyType><anyType i:type="AnnotationLayer"><Guid>lamella-guid-1</Guid><StagePosition><x>0.5</x><y>0.25</y></StagePosition><RealDisplayName>Lamella 1</RealDisplayName></anyType></Layers></LayerGroup></LayerGroups><displayName>TestProject</displayName></PerseusProject>"#;

    const UNKNOWN_LAYER_PROJECT_XML: &str = r#"<PerseusProject><LayerGroups><LayerGroup><displayName>grid1</displayName><Layers><anyType i:type="SomethingNew"><Guid>some-guid</Guid></anyType></Layers></LayerGroup></LayerGroups><displayName>TestProject</displayName></PerseusProject>"#;

    fn make_temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mapos_test_xml_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn layer_with_overlap(horizontal: Option<u32>, vertical: Option<u32>) -> Layer {
        Layer {
            kind: LayerType::TileLayer,
            stage_position: None,
            pixel_size: None,
            tiles: None,
            name: None,
            lamella_metadata: String::new(),
            overlap_horizontal: horizontal.map(|value| Value { value }),
            overlap_vertical: vertical.map(|value| Value { value }),
            scan_resolution: None,
        }
    }

    #[test]
    fn site_parameters_deserializes_angle_and_success_status() {
        let params: SiteParameters = from_str(SITE_PARAMETERS_XML).unwrap();

        let angle = params
            .lamella_position
            .angle
            .value
            .expect("angle should be parsed");
        assert!((angle - 0.10472).abs() < 1e-4, "angle was {angle}");
        assert!(matches!(params.lamella_status, LamellaStatus::Success));
    }

    #[test]
    fn site_parameters_maps_unrecognized_status_to_unknown_variant() {
        let xml = r#"<SiteParameters><lamellaMechanicalPosition><AT><_x003C_Radians_x003E_k__BackingField>0.1</_x003C_Radians_x003E_k__BackingField></AT></lamellaMechanicalPosition><lamellaStatus>SomethingElse</lamellaStatus></SiteParameters>"#;
        let params: SiteParameters = from_str(xml).unwrap();

        assert!(matches!(params.lamella_status, LamellaStatus::Unknown));
    }

    #[test]
    fn site_parameters_treats_empty_at_element_as_missing_angle() {
        let xml = r#"<SiteParameters><lamellaMechanicalPosition><AT/></lamellaMechanicalPosition><lamellaStatus>Failed</lamellaStatus></SiteParameters>"#;
        let params: SiteParameters = from_str(xml).unwrap();

        assert!(params.lamella_position.angle.value.is_none());
    }

    #[test]
    fn image_set_deserializes_width_and_height_attributes() {
        let image_set: ImageSet = from_str(IMAGESET_XML).unwrap();

        assert!((image_set.image_set.width - 4096.0).abs() < 1e-4);
        assert!((image_set.image_set.height - 3072.0).abs() < 1e-4);
    }

    #[test]
    fn perseus_project_deserializes_grid_layers_tiles_and_lamella() {
        let project: PerseusProject = from_str(MINIMAL_PROJECT_XML).unwrap();

        assert_eq!(project.project_name, "TestProject");
        assert_eq!(project.layer_groups.grid_group.len(), 1);

        let grid = &project.layer_groups.grid_group[0];
        assert_eq!(grid.grid_name, "grid1");
        assert_eq!(grid.layers.anytype.len(), 2);

        let tile_layer = &grid.layers.anytype[0];
        assert!(matches!(tile_layer.kind, LayerType::TileLayer));
        assert_eq!(tile_layer.lamella_metadata, "tile-layer-guid");

        let stage = tile_layer
            .stage_position
            .as_ref()
            .expect("tile layer stage position");
        let (x, y, r) = stage.get_coord();
        assert!((x - 1.0).abs() < 1e-6, "x was {x}");
        assert!((y - 2.0).abs() < 1e-6, "y was {y}");
        assert!((r - 5.0).abs() < 1e-6, "r was {r}");

        let pixel_size = tile_layer.pixel_size.as_ref().expect("pixel size");
        assert!((pixel_size.value - 1.5e-9_f32).abs() < 1e-12);

        let scan = tile_layer
            .scan_resolution
            .as_ref()
            .expect("scan resolution");
        assert_eq!(scan.get_resolution(), (2048, 2048));

        assert_eq!(tile_layer.get_overlap(), (10, 20));

        let tiles = tile_layer.tiles.as_ref().expect("tiles for serialization");
        assert_eq!(tiles.tiles.len(), 2);
        assert!(tiles.tiles[0].acquired);
        assert_eq!(tiles.tiles[0].column, 1);
        assert_eq!(tiles.tiles[0].row, 2);
        let records = tiles.tiles[0].tile_records.as_ref().expect("tile records");
        assert_eq!(records.record.filename, "tile_001_002.tif");
        assert!(!tiles.tiles[1].acquired);
        assert!(tiles.tiles[1].tile_records.is_none());

        let annotation_layer = &grid.layers.anytype[1];
        assert!(matches!(annotation_layer.kind, LayerType::AnnotationLayer));
        assert_eq!(annotation_layer.name.as_deref(), Some("Lamella 1"));
        assert_eq!(annotation_layer.lamella_metadata, "lamella-guid-1");
        let stage = annotation_layer
            .stage_position
            .as_ref()
            .expect("lamella stage position");
        assert!((stage.x - 0.5).abs() < 1e-6, "x was {}", stage.x);
        assert!((stage.y - 0.25).abs() < 1e-6, "y was {}", stage.y);
    }

    #[test]
    fn perseus_project_maps_unrecognized_layer_type_to_unknown() {
        let project: PerseusProject = from_str(UNKNOWN_LAYER_PROJECT_XML).unwrap();

        let layer = &project.layer_groups.grid_group[0].layers.anytype[0];
        assert!(matches!(layer.kind, LayerType::Unknown));
    }

    #[test]
    fn stage_position_get_coord_defaults_rotation_to_zero_when_r_is_none() {
        let position = StagePosition {
            r: None,
            x: 1.0,
            y: 2.0,
        };

        let (x, y, r) = position.get_coord();
        assert!((x - 1.0).abs() < 1e-6, "x was {x}");
        assert!((y - 2.0).abs() < 1e-6, "y was {y}");
        assert!((r - 0.0).abs() < 1e-6, "r was {r}");
    }

    #[test]
    fn stage_position_get_coord_returns_rotation_when_r_is_present() {
        let position = StagePosition {
            r: Some(5.0),
            x: 1.0,
            y: 2.0,
        };

        let (x, y, r) = position.get_coord();
        assert!((x - 1.0).abs() < 1e-6, "x was {x}");
        assert!((y - 2.0).abs() < 1e-6, "y was {y}");
        assert!((r - 5.0).abs() < 1e-6, "r was {r}");
    }

    #[test]
    fn scan_resolution_get_resolution_returns_width_and_height() {
        let resolution = ScanResolution {
            width: 2048,
            height: 1536,
        };

        assert_eq!(resolution.get_resolution(), (2048, 1536));
    }

    #[test]
    fn layer_get_overlap_returns_both_values_when_both_are_present() {
        let layer = layer_with_overlap(Some(10), Some(20));

        assert_eq!(layer.get_overlap(), (10, 20));
    }

    #[test]
    fn layer_get_overlap_returns_zeros_when_only_horizontal_is_present() {
        let layer = layer_with_overlap(Some(10), None);

        assert_eq!(layer.get_overlap(), (0, 0));
    }

    #[test]
    fn layer_get_overlap_returns_zeros_when_both_are_missing() {
        let layer = layer_with_overlap(None, None);

        assert_eq!(layer.get_overlap(), (0, 0));
    }

    #[test]
    fn extract_parsed_data_fills_grid_from_xml_and_defaults_missing_files() {
        let xml: PerseusProject = from_str(MINIMAL_PROJECT_XML).unwrap();

        // The path does not exist: lamella metadata and pyramid reads fail gracefully
        // (println + defaults), so extraction still succeeds.
        let data = extract_parsed_data(PathBuf::from("/nonexistent_mapos_test_path"), xml)
            .expect("extraction should succeed even without metadata files");

        assert_eq!(data.project_name, "TestProject");
        assert_eq!(data.grids_data.len(), 1);

        let grid = &data.grids_data[0];
        assert_eq!(grid.grid_name, "grid1");
        assert!((grid.grid_position.x - 1.0).abs() < 1e-6);
        assert!((grid.grid_position.y - 2.0).abs() < 1e-6);
        assert!(
            (grid.rotation - 5.0).abs() < 1e-6,
            "rotation was {}",
            grid.rotation
        );
        assert!((grid.pixel_size - 1.5e-9_f32).abs() < 1e-12);
        assert_eq!(grid.scan_resolution, (2048, 2048));
        assert_eq!(grid.overlap, (10, 20));

        assert_eq!(grid.tiles.len(), 1);
        assert_eq!(grid.tiles[0].filename, "tile_001_002.tif");
        assert_eq!(grid.tiles[0].column, 1);
        assert_eq!(grid.tiles[0].row, 2);

        assert_eq!(grid.lamellae.len(), 1);
        assert_eq!(grid.lamellae[0].lamella_name, "Lamella 1");
        assert!((grid.lamellae[0].lamella_position.x - 0.5).abs() < 1e-6);
        assert!((grid.lamellae[0].lamella_position.y - 0.25).abs() < 1e-6);
        // Cryo.data is missing: angle keeps its 0.0 default and status stays Success.
        assert!(grid.lamellae[0].angle.abs() < 1e-6);
        assert!(matches!(
            &grid.lamellae[0].lamella_status,
            LamellaStatus::Success
        ));
        // pyramid.xml is missing: full_size keeps its (0.0, 0.0) default.
        assert!(grid.full_size.0.abs() < 1e-6);
        assert!(grid.full_size.1.abs() < 1e-6);
    }

    #[test]
    fn get_tileset_path_finds_plain_stitched_tile_set_folder() {
        let tmp = make_temp_dir("tileset_plain");
        let grid_dir = tmp.join("LayersData").join("grid1");
        fs::create_dir_all(grid_dir.join("Tile Set (stitched)")).unwrap();

        let grid = String::from("grid1");
        let result = get_tileset_path(&tmp, &grid).unwrap();

        let path = result.expect("expected a tileset path");
        assert!(path.ends_with("Tile Set (stitched)"));
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("(stitched)")
        );

        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn get_tileset_path_finds_numbered_stitched_tile_set_folder() {
        let tmp = make_temp_dir("tileset_numbered");
        let grid_dir = tmp.join("LayersData").join("grid1");
        fs::create_dir_all(grid_dir.join("Tile Set (2) (stitched)")).unwrap();
        // Non-stitched sibling folders must be ignored.
        fs::create_dir_all(grid_dir.join("Tile Set (2)")).unwrap();

        let grid = String::from("grid1");
        let result = get_tileset_path(&tmp, &grid).unwrap();

        let path = result.expect("expected a tileset path");
        assert!(path.ends_with("Tile Set (2) (stitched)"));

        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn get_tileset_path_returns_none_when_no_stitched_folder_exists() {
        let tmp = make_temp_dir("tileset_none");
        let grid_dir = tmp.join("LayersData").join("grid1");
        fs::create_dir_all(grid_dir.join("Tile Set")).unwrap();
        fs::create_dir_all(grid_dir.join("Electron Snapshot")).unwrap();

        let grid = String::from("grid1");
        let result = get_tileset_path(&tmp, &grid).unwrap();

        assert!(result.is_none());

        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn get_tileset_path_returns_error_when_grid_folder_is_missing() {
        let tmp = make_temp_dir("tileset_missing");
        fs::create_dir_all(tmp.join("LayersData")).unwrap();

        let grid = String::from("grid1");
        let result = get_tileset_path(&tmp, &grid);

        assert!(result.is_err());

        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn parse_project_reads_full_project_fixture_from_temp_dir() {
        let tmp = make_temp_dir("parse_project_full");
        fs::write(tmp.join("MapsProject.xml"), MINIMAL_PROJECT_XML).unwrap();

        let metadata_dir = tmp.join("MetaData").join("lamella-guid-1");
        fs::create_dir_all(&metadata_dir).unwrap();
        fs::write(metadata_dir.join("Cryo.data"), SITE_PARAMETERS_XML).unwrap();

        let pyramid_dir = tmp
            .join("LayersData")
            .join("grid1")
            .join("Tile Set (stitched)")
            .join("T000-Z000-CH0")
            .join("data");
        fs::create_dir_all(&pyramid_dir).unwrap();
        fs::write(pyramid_dir.join("pyramid.xml"), IMAGESET_XML).unwrap();

        let data = parse_project(tmp.clone()).expect("project should parse");

        assert_eq!(data.project_name, "TestProject");
        assert_eq!(data.root_path, tmp);
        assert_eq!(data.grids_data.len(), 1);

        let grid = &data.grids_data[0];
        assert_eq!(grid.grid_name, "grid1");
        assert!(
            (grid.rotation - 5.0).abs() < 1e-6,
            "rotation was {}",
            grid.rotation
        );
        assert_eq!(grid.tiles.len(), 1);
        assert_eq!(grid.tiles[0].filename, "tile_001_002.tif");

        assert_eq!(grid.lamellae.len(), 1);
        assert_eq!(grid.lamellae[0].lamella_name, "Lamella 1");
        assert!(
            (grid.lamellae[0].angle - 0.10472).abs() < 1e-4,
            "angle was {}",
            grid.lamellae[0].angle
        );
        assert!(matches!(
            &grid.lamellae[0].lamella_status,
            LamellaStatus::Success
        ));

        assert!((grid.full_size.0 - 4096.0).abs() < 1e-4);
        assert!((grid.full_size.1 - 3072.0).abs() < 1e-4);

        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn parse_project_returns_error_when_maps_project_xml_is_missing() {
        let tmp = make_temp_dir("parse_project_missing");

        let result = parse_project(tmp.clone());

        assert!(result.is_err());

        fs::remove_dir_all(&tmp).unwrap();
    }
}
