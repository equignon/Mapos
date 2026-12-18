use super::maps::*;
use iced::Color;
use image::RgbaImage;

fn sample_grid() -> GridData {
    GridData::new(
        RgbaImage::new(2, 2),
        (100.0, 50.0),
        vec![LamellaSite::new(
            "Lamella 1".to_string(),
            Position::new(1.0, 2.0),
            Some(Color::WHITE),
            30.0,
            LamellaStatus::InProgress,
        )],
    )
}

#[test]
fn new_maps_data_starts_with_an_empty_maps_hashmap() {
    let maps_data = MapsData::new();
    assert!(
        maps_data.maps.is_empty(),
        "MapsData::new() should produce an empty maps HashMap"
    );
}

#[test]
fn add_grid_inserts_grid_that_is_retrievable_by_key() {
    let mut maps_data = MapsData::new();
    maps_data.add_grid("project - grid".to_string(), sample_grid());
    let retrieved = maps_data.maps.get("project - grid");
    assert!(
        retrieved.is_some(),
        "added grid should be retrievable via maps.get(key)"
    );
    assert_eq!(maps_data.maps.len(), 1, "one insert should yield len 1");
}

// At the moment adding a new grid with the same name overwrites the existing one
// TODO change this behaviour in the future
#[test]
fn add_grid_with_existing_key_overwrites_instead_of_growing() {
    let mut maps_data = MapsData::new();
    maps_data.add_grid("k".to_string(), sample_grid());
    maps_data.add_grid("k".to_string(), sample_grid());
    assert_eq!(
        maps_data.maps.len(),
        1,
        "inserting the same key twice must keep len at 1"
    );
}

#[test]
fn delete_grid_on_existing_key_returns_grid_and_removes_it() {
    let mut maps_data = MapsData::new();
    maps_data.add_grid("k".to_string(), sample_grid());
    let removed = maps_data.delete_grid("k");
    assert!(removed.is_some(), "delete_grid should return Some(grid)");
    assert!(
        !maps_data.maps.contains_key("k"),
        "key should be gone after delete_grid"
    );
    assert_eq!(maps_data.maps.len(), 0, "map should be empty after delete");
}

#[test]
fn delete_grid_on_missing_key_returns_none() {
    let mut maps_data = MapsData::new();
    assert!(
        maps_data.delete_grid("missing").is_none(),
        "delete_grid on a missing key should return None"
    );
}

#[test]
fn grid_data_new_stores_stitched_map_map_size_and_lamellae() {
    let grid = GridData::new(
        RgbaImage::new(2, 2),
        (100.0, 50.0),
        vec![LamellaSite::new(
            "L1".to_string(),
            Position::new(1.0, 2.0),
            Some(Color::WHITE),
            30.0,
            LamellaStatus::InProgress,
        )],
    );
    assert_eq!(grid.stitched_map.width(), 2, "stitched_map width");
    assert_eq!(grid.stitched_map.height(), 2, "stitched_map height");
    assert!(
        (grid.map_size.0 - 100.0).abs() < 1e-4,
        "map_size.0 should be 100.0, got {}",
        grid.map_size.0
    );
    assert!(
        (grid.map_size.1 - 50.0).abs() < 1e-4,
        "map_size.1 should be 50.0, got {}",
        grid.map_size.1
    );
    assert_eq!(grid.lamellae.len(), 1, "one lamella was passed in");
}

#[test]
fn lamella_site_new_stores_all_fields() {
    let site = LamellaSite::new(
        "Lamella 1".to_string(),
        Position::new(3.0, 4.0),
        Some(Color::WHITE),
        45.0,
        LamellaStatus::InProgress,
    );
    assert_eq!(site.name, "Lamella 1", "name should be stored");
    assert!(
        (site.position.x - 3.0).abs() < 1e-4,
        "position.x should be 3.0, got {}",
        site.position.x
    );
    assert!(
        (site.position.y - 4.0).abs() < 1e-4,
        "position.y should be 4.0, got {}",
        site.position.y
    );
    assert_eq!(site.color, Some(Color::WHITE), "color should be WHITE");
    assert!(
        (site.angle - 45.0).abs() < 1e-4,
        "angle should be 45.0, got {}",
        site.angle
    );
    assert!(
        matches!(site.status, LamellaStatus::InProgress),
        "status should be InProgress"
    );
}

#[test]
fn position_new_stores_x_and_y_coordinates() {
    let position = Position::new(1.5, -2.5);
    assert!(
        (position.x - 1.5).abs() < 1e-4,
        "x should be 1.5, got {}",
        position.x
    );
    assert!(
        (position.y - (-2.5)).abs() < 1e-4,
        "y should be -2.5, got {}",
        position.y
    );
}
