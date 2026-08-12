use iced::widget::container;
use iced::{Background, Border, Color};

pub fn toolbar() -> container::Style {
    container::Style {
        text_color: None,
        ..Default::default()
    }
}

pub fn canvas() -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0, 0, 0))),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: Color::from_rgb8(60, 60, 60),
        },
        text_color: None,
        ..Default::default()
    }
}
