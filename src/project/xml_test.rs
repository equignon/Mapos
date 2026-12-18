use super::xml::*;
use quick_xml::de::from_str;
use std::fs;
use std::path::PathBuf;

// Inline copies of real Maps XML shapes
const SITE_PARAMETERS_XML: &str = r#"<SiteParameters><lamellaMechanicalPosition><AT><_x003C_Radians_x003E_k__BackingField>0.10472</_x003C_Radians_x003E_k__BackingField></AT></lamellaMechanicalPosition><lamellaStatus>Success</lamellaStatus></SiteParameters>"#;

const IMAGESET_XML: &str = r#"<ImageSet><imageset width="4096" height="3072"/></ImageSet>"#;

const MINIMAL_PROJECT_XML: &str = r#"<PerseusProject><LayerGroups><LayerGroup><displayName>grid1</displayName><Layers><anyType i:type="TileLayer"><Guid>tile-layer-guid</Guid><StagePosition><r>5.0</r><x>1.0</x><y>2.0</y></StagePosition><pixelSize Value="1.5e-9"/><scanResolution><width>2048</width><height>2048</height></scanResolution><overlapHorizontal><_value>10</_value></overlapHorizontal><overlapVertical><_value>20</_value></overlapVertical><tilesForSerialization><TileData><acquired>true</acquired><column>1</column><row>2</row><tileImageRecordsList><TileImageRecord><filename>tile_001_002.tif</filename></TileImageRecord></tileImageRecordsList></TileData><TileData><acquired>false</acquired><column>0</column><row>0</row></TileData></tilesForSerialization></anyType><anyType i:type="AnnotationLayer"><Guid>lamella-guid-1</Guid><StagePosition><x>0.5</x><y>0.25</y></StagePosition><RealDisplayName>Lamella 1</RealDisplayName></anyType></Layers></LayerGroup></LayerGroups><displayName>TestProject</displayName></PerseusProject>"#;

const UNKNOWN_LAYER_PROJECT_XML: &str = r#"<PerseusProject><LayerGroups><LayerGroup><displayName>grid1</displayName><Layers><anyType i:type="SomethingNew"><Guid>some-guid</Guid></anyType></Layers></LayerGroup></LayerGroups><displayName>TestProject</displayName></PerseusProject>"#;

fn make_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mapos_test_xml_{name}_{}", std::process::id()));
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
