use crate::MaposApp;
use crate::messages::Message;
use crate::program::canvas;
use crate::styles::containers;
use iced::widget::{Canvas, ComboBox, button, column, container, row, slider, stack};
use iced::{Element, Length};

impl MaposApp {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        /*--------------------------------------- Toolbar ----------------------------------------*/

        let load_image = button("Load").on_press(Message::LoadProject);

        let delete_image = button("Delete").on_press(Message::DeleteGrid);

        let grid_select = ComboBox::new(
            &self.grids,
            "Select grid...",
            self.selected_grid.as_ref(),
            Message::GridSelected,
        );

        let flip_map = button("Flip grid").on_press(Message::FlipMap);

        let flip_lamellae = button("Flip lamellae").on_press(Message::FlipLamellae);

        let rotation_slider = slider(-180.0..=180.0, self.rotation, Message::RotationChanged);

        let reset_view = button("Reset").on_press(Message::ResetView);

        let toolbar = container(
            row![
                load_image,
                delete_image,
                grid_select,
                flip_map,
                flip_lamellae,
                rotation_slider,
                reset_view,
            ]
            .spacing(10),
        )
        .style(|_| containers::toolbar());

        /*--------------------------------------- Canvas -----------------------------------------*/

        let canvas = if let Some(selected) = self.selected_grid.as_ref() {
            if let Some(grid_ref) = self.app_maps.maps.get(selected) {
                let image = Canvas::new(canvas::ImageCanvas::new(
                    self.handle.as_ref(),
                    grid_ref.map_size,
                    self.rotation,
                    self.flipped_grid,
                    self.zoom,
                    self.pan,
                ))
                .width(Length::Fill)
                .height(Length::Fill);

                if self.handle.is_some() {
                    let overlay = Canvas::new(canvas::OverlayCanvas::new(
                        Some(&grid_ref.lamellae),
                        grid_ref.map_size,
                        self.rotation,
                        self.flipped_lamellae,
                        self.zoom,
                        self.pan,
                    ))
                    .width(Length::Fill)
                    .height(Length::Fill);

                    stack![image, overlay]
                } else {
                    stack![image]
                }
            } else {
                stack![container("").width(Length::Fill).height(Length::Fill)]
            }
        } else {
            stack![container("").width(Length::Fill).height(Length::Fill)]
        };

        let canvas_container = container(canvas)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| containers::canvas());

        /*--------------------------------------- Layout -----------------------------------------*/

        column![toolbar, canvas_container]
            .padding(10)
            .spacing(10)
            .height(Length::Fill)
            .into()
    }
}
