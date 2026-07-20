use serde::Deserialize;

#[derive(Deserialize)]
struct AnyType {
    #[serde(rename = "@i:type")]
    field_type: Option<String>,

    #[serde(rename = "tilesForSerialization")]
    tiles_for_serialization: Option<TilesForSerialization>,
}

#[derive(Deserialize)]
struct TilesForSerialization {
    #[serde(rename = "TileData", default)]
    tiles: Vec<TileData>,
}

#[derive(Deserialize)]
struct TileData {
    acquired: bool,
    column: i32,
    row: i32,

    #[serde(rename = "tileImageRecordsList")]
    tile_image_records_list: Option<TileImageRecordsList>,
}

#[derive(Deserialize)]
struct TileImageRecordsList {
    #[serde(rename = "TileImageRecord")]
    tile_image_record: TileImageRecord,
}

#[derive(Deserialize)]
struct TileImageRecord {
    filename: String,
}
