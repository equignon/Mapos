use iced::{Element, Length, Point};
use iced::widget::{button, container, Canvas, column, row, combo_box, ComboBox, stack};
use crate::{program, MaposApp};
use crate::messages::Message;
use crate::styles::containers;

impl MaposApp {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        /*--------------------------------------- Toolbar ----------------------------------------*/

        let load_image = button("Load").on_press(Message::LoadProject);
        let delete_image = button("Delete").on_press(Message::DeleteProject);
        let grid_select = ComboBox::new(
            &self.grids,
            "Select grid...",
            self.selected_grid.as_ref(),
            Message::GridSelected,
        );
        let flip_map = button("Flip").on_press(Message::FlipMap);

        let toolbar = container(
            row![load_image, delete_image, grid_select, flip_map].spacing(10)
        ).style(|_| containers::toolbar());

        /*--------------------------------------- Canvas -----------------------------------------*/
        let image = Canvas::new(program::canvas::ImageCanvas {
            handle: self.handle.clone(),
            annotated_sites: None,
            img_size: self.img_size,
            rotation: self.rotation,
        }).width(Length::Fill).height(Length::Fill);

        let canvas = if self.handle.is_some() {
            let overlay = Canvas::new(program::canvas::OverlayCanvas {
                img_size: self.img_size,
                rotation: self.rotation,
                point: Point::new(-104.3, -124.24),
            }).width(Length::Fill).height(Length::Fill);

            stack![image, overlay]
        } else {
            stack![image]
        };

        let canvas_container = container(canvas)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| containers::canvas());

        /*--------------------------------------- Layout -----------------------------------------*/

        column![toolbar, canvas_container].padding(10).spacing(10).height(Length::Fill).into()
    }
}