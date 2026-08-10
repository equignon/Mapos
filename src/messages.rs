//===================================== Application messages =====================================//

#[derive(Clone)]
pub(crate) enum Message {
    LoadProject,
    DeleteProject,
    GridSelected(String),
    ChangeMap,
    FlipMap,
    RotationChanged(f32),
}