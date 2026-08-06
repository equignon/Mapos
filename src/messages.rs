use std::collections::HashMap;
use image::RgbaImage;

//===================================== Application messages =====================================//

#[derive(Clone)]
pub(crate) enum Message {
    LoadProject,
    DeleteProject,
    AddMap(((f32,f32), HashMap<String, RgbaImage>)),
    GridSelected(String),
    ChangeMap,
    FlipMap,
    RotationChanged(f32),
}