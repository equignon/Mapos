//===================================== Application messages =====================================//

#[derive(Clone, Debug)]
pub(crate) enum Message {
    LoadProject,
    DeleteGrid,
    GridSelected(String),
    ChangeMap,
    FlipMap,
    FlipLamellae,
    RotationChanged(f32),
    ZoomChanged {
        factor: f32,
        pan_delta: iced::Vector,
    },
    PanChanged(iced::Vector),
    ResetView,
}
