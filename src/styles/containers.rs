use iced::{Background, Color, Border};
use iced::widget::container;

pub fn toolbar() -> container::Style {
    container::Style {
        text_color: None,
        ..Default::default()
    }
}

pub fn canvas() -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(30, 30, 30))),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: Color::from_rgb8(60, 60, 60),
        },
        text_color: None,
        ..Default::default()
    }
}
