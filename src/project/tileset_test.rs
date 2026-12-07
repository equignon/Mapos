use super::maps::Position;
use super::tileset::{angle_palette, create_lamella_sites, get_tileset_folder};
use super::xml::{LamellaStatus, LamellaXML};
use iced::Color;
use std::collections::BTreeSet;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};
use std::fs;
use std::path::PathBuf;

fn lamella(name: &str, x: f32, y: f32, angle: f32, status: LamellaStatus) -> LamellaXML {
    LamellaXML {
        lamella_name: name.to_string(),
        lamella_position: Position { x, y },
        angle,
        lamella_status: status,
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mapos_test_ts_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

//======================================= angle_palette =======================================//

#[test]
fn angle_palette_assigns_premade_colors_in_ascending_angle_order() {
    let xml = vec![
        lamella("a", 0.0, 0.0, FRAC_PI_6, LamellaStatus::Success), // 30° AT -> 33
        lamella("b", 0.0, 0.0, 0.104721, LamellaStatus::Success),  // 6° AT -> 9
    ];

    let palette = angle_palette(&xml).unwrap();

    let keys: BTreeSet<u32> = palette.keys().copied().collect();
    assert_eq!(keys, BTreeSet::from([9, 33]));
    // BTreeSet iteration is ascending: 9 gets premade[0], 33 gets premade[1]
    assert_eq!(palette.get(&9), Some(&Color::from_rgb8(0, 128, 255)));
    assert_eq!(palette.get(&33), Some(&Color::from_rgb8(127, 0, 255)));
}

#[test]
fn angle_palette_excludes_failed_and_unknown_lamellae() {
    let xml = vec![
        lamella("ok", 0.0, 0.0, 0.104721, LamellaStatus::Success), // 6° AT -> 9
        lamella("failed", 0.0, 0.0, 0.314, LamellaStatus::Failed), // 18.0° AT -> 21
        lamella("unknown", 0.0, 0.0, 0.4, LamellaStatus::Unknown), // 22.9° AT -> 26
    ];

    let palette = angle_palette(&xml).unwrap();

    assert_eq!(palette.len(), 1);
    assert!(palette.contains_key(&9));
    assert!(!palette.contains_key(&21), "Failed angles must be excluded");
    assert!(
        !palette.contains_key(&26),
        "Unknown angles must be excluded"
    );
}

#[test]
fn angle_palette_includes_in_progress_lamellae() {
    let xml = vec![
        lamella("ok", 0.0, 0.0, 0.104721, LamellaStatus::Success), // 6° AT -> 9
        lamella("wip", 0.0, 0.0, 0.2, LamellaStatus::InProgress),  // 11.5° AT -> 14
    ];

    let palette = angle_palette(&xml).unwrap();

    assert_eq!(palette.len(), 2);
    assert!(palette.contains_key(&9), "Success angles must be included");
    assert!(
        palette.contains_key(&14),
        "InProgress angles must be included"
    );
}

#[test]
fn angle_palette_keeps_all_seven_distinct_angles_in_random_branch() {
    // AT of 0°, 5°, 10°, 15°, 20°, 25°, 30° -> milling angles 3, 8, 13, 18, 23, 28, 33
    let degrees: [f32; 7] = [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0];
    let angles: Vec<f32> = degrees.iter().map(|&deg| deg.to_radians()).collect();
    let xml: Vec<LamellaXML> = angles
        .iter()
        .enumerate()
        .map(|(i, a)| lamella(&format!("l{i}"), 0.0, 0.0, *a, LamellaStatus::Success))
        .collect();

    let palette = angle_palette(&xml).unwrap();

    assert_eq!(
        palette.len(),
        7,
        "random branch must still assign one color per angle"
    );
    let keys: BTreeSet<u32> = palette.keys().copied().collect();
    assert_eq!(keys, BTreeSet::from([3, 8, 13, 18, 23, 28, 33]));
}

#[test]
fn angle_palette_returns_empty_map_for_empty_input() {
    let palette = angle_palette(&[]).unwrap();

    assert!(palette.is_empty());
}

//==================================== create_lamella_sites ===================================//

#[test]
fn create_lamella_sites_computes_relative_position_without_rotation() {
    let lamellae = vec![lamella(
        "lam_a",
        1e-6,
        2e-6,
        0.104721,
        LamellaStatus::Success,
    )];

    let sites = create_lamella_sites(
        &1e-9,
        &Position::new(0.0, 0.0),
        &lamellae,
        &(1000.0, 1000.0),
        &(1000.0, 1000.0),
        &0.0,
    )
    .unwrap();

    assert_eq!(sites.len(), 1);
    let site = &sites[0];
    assert!(
        (site.position.x - -1000.0).abs() < 1e-3,
        "x was {}",
        site.position.x
    );
    assert!(
        (site.position.y - -2000.0).abs() < 1e-3,
        "y was {}",
        site.position.y
    );
    // 0.104721 rad AT = 6° -> 6 + 3 = 9° milling angle
    assert!((site.angle - 9.0).abs() < 1e-3, "angle was {}", site.angle);
    assert_eq!(site.color, Some(Color::from_rgb8(0, 128, 255)));
    assert_eq!(site.name, "lam_a");
    assert!(matches!(site.status, LamellaStatus::Success));
}

#[test]
fn create_lamella_sites_applies_ninety_degree_rotation() {
    let rotation = 90.0_f32; // degrees; to_radians() gives FRAC_PI_2
    let theta = rotation.to_radians();
    assert!(
        (theta - FRAC_PI_2).abs() < 1e-6,
        "90 degrees should convert to FRAC_PI_2 radians"
    );

    let lamellae = vec![lamella(
        "lam_a",
        1e-6,
        2e-6,
        0.104721,
        LamellaStatus::Success,
    )];

    let sites = create_lamella_sites(
        &1e-9,
        &Position::new(0.0, 0.0),
        &lamellae,
        &(1000.0, 1000.0),
        &(1000.0, 1000.0),
        &rotation,
    )
    .unwrap();

    // Expected values computed with the same f32 sin_cos formula as the implementation
    let (sin_t, cos_t) = theta.sin_cos();
    let l_x = 1e-6 * cos_t - 2e-6 * sin_t;
    let l_y = 1e-6 * sin_t + 2e-6 * cos_t;
    let expected_x = -l_x / 1e-9;
    let expected_y = -l_y / 1e-9;

    let site = &sites[0];
    assert!(
        (site.position.x - expected_x).abs() < 1e-3,
        "x was {}, expected {}",
        site.position.x,
        expected_x
    );
    assert!(
        (site.position.y - expected_y).abs() < 1e-3,
        "y was {}, expected {}",
        site.position.y,
        expected_y
    );
    // Hand-computed: rotating (1e-6, 2e-6) by 90 deg and negating gives ~(2000, -1000) px
    assert!(
        (site.position.x - 2000.0).abs() < 1e-3,
        "x was {}",
        site.position.x
    );
    assert!(
        (site.position.y - -1000.0).abs() < 1e-3,
        "y was {}",
        site.position.y
    );
}

#[test]
fn create_lamella_sites_scales_by_real_size_over_stitched_size() {
    let lamellae = vec![lamella(
        "lam_a",
        1e-6,
        0.0,
        0.104721,
        LamellaStatus::Success,
    )];

    let sites = create_lamella_sites(
        &1e-9,
        &Position::new(0.0, 0.0),
        &lamellae,
        &(1000.0, 1000.0), // stitched map size
        &(2000.0, 2000.0), // real size -> scale factor 2.0
        &0.0,
    )
    .unwrap();

    let site = &sites[0];
    assert!(
        (site.position.x - -500.0).abs() < 1e-3,
        "x was {}",
        site.position.x
    );
    assert!(
        (site.position.y - 0.0).abs() < 1e-3,
        "y was {}",
        site.position.y
    );
}

#[test]
fn create_lamella_sites_returns_error_for_zero_pixel_size() {
    let lamellae = vec![lamella("lam_a", 0.0, 0.0, 0.104721, LamellaStatus::Success)];

    let result = create_lamella_sites(
        &0.0,
        &Position::new(0.0, 0.0),
        &lamellae,
        &(1000.0, 1000.0),
        &(1000.0, 1000.0),
        &0.0,
    );

    assert!(result.is_err(), "pixel_size 0.0 must be rejected");
}

#[test]
fn create_lamella_sites_returns_error_for_negative_pixel_size() {
    let lamellae = vec![lamella("lam_a", 0.0, 0.0, 0.104721, LamellaStatus::Success)];

    let result = create_lamella_sites(
        &-1.0,
        &Position::new(0.0, 0.0),
        &lamellae,
        &(1000.0, 1000.0),
        &(1000.0, 1000.0),
        &0.0,
    );

    assert!(result.is_err(), "pixel_size -1.0 must be rejected");
}

#[test]
fn create_lamella_sites_subtracts_grid_position_offset() {
    let lamellae = vec![lamella(
        "lam_a",
        1e-6,
        0.0,
        0.104721,
        LamellaStatus::Success,
    )];

    let sites = create_lamella_sites(
        &1e-9,
        &Position::new(1e-6, 0.0),
        &lamellae,
        &(1000.0, 1000.0),
        &(1000.0, 1000.0),
        &0.0,
    )
    .unwrap();

    let site = &sites[0];
    assert!(
        (site.position.x - 0.0).abs() < 1e-3,
        "x was {}",
        site.position.x
    );
    assert!(
        (site.position.y - 0.0).abs() < 1e-3,
        "y was {}",
        site.position.y
    );
}

//==================================== get_tileset_folder =====================================//

#[test]
fn get_tileset_folder_skips_stitched_and_finds_numbered_tile_set() {
    let dir = temp_dir("numbered");
    fs::create_dir_all(dir.join("Tile Set (stitched)")).unwrap();
    fs::create_dir_all(dir.join("Tile Set (2)")).unwrap();

    let result = get_tileset_folder(&dir);

    let path = result.expect("a numbered Tile Set folder should be found");
    assert_eq!(
        path.file_name().and_then(|n| n.to_str()),
        Some("Tile Set (2)")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn get_tileset_folder_accepts_plain_tile_set_folder() {
    let dir = temp_dir("plain");
    fs::create_dir_all(dir.join("Tile Set")).unwrap();
    fs::create_dir_all(dir.join("Tile Set (stitched)")).unwrap();

    let result = get_tileset_folder(&dir);

    let path = result.expect("the plain Tile Set folder should be found");
    assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("Tile Set"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn get_tileset_folder_returns_none_when_only_stitched_folder_exists() {
    let dir = temp_dir("only_stitched");
    fs::create_dir_all(dir.join("Tile Set (stitched)")).unwrap();

    let result = get_tileset_folder(&dir);

    assert!(result.is_none(), "the (stitched) folder must be skipped");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn get_tileset_folder_returns_none_for_nonexistent_directory() {
    let dir = temp_dir("missing");
    assert!(!dir.exists());

    let result = get_tileset_folder(&dir);

    assert!(result.is_none(), "a missing directory must yield None");
}
