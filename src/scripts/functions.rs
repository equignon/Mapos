use std::path::PathBuf;
use crate::Message;
use rfd::FileDialog;

fn check_folder_struct(folder: &PathBuf) -> Option<PathBuf> {
    // Function that checks if required files are present. Pretty basic for now
    // TODO: add more checks

    let file = folder.join("Tile Set (stitched)/MultiChannelParams.xml");

    if file.exists() {
        Some(folder.join("Tile Set (stitched)/T000-Z000-CH0/data/l_0/c_0/tile_0.tif"))
    } else {
        None
    }
}

pub(crate) fn load_project() -> Option<Message> {
    let folder = FileDialog::new()
        .set_directory(".")
        .pick_folder()?;

    let map_path = check_folder_struct(&folder)?;
    
    Some(Message::AddMap(map_path))
}