//===================================== Application messages =====================================//

#[derive(Clone)]
pub(crate) enum Message {
    LoadProject,
    DeleteGrid,
    GridSelected(String),
    ChangeMap,
    FlipMap,
    RotationChanged(f32),
}