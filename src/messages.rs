//===================================== Application messages =====================================//

#[derive(Clone, Debug)]
pub(crate) enum Message {
    LoadProject,
    DeleteGrid,
    GridSelected(String),
    ChangeMap,
    FlipMap,
    RotationChanged(f32),
}