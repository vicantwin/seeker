use ply_engine::prelude::*;

const MIN_WIDTH: f32 = 600.0;
const MAX_WIDTH: f32 = 1400.0;

fn scale() -> f32 {
    ((screen_width() - MIN_WIDTH) / (MAX_WIDTH - MIN_WIDTH)).clamp(0.0, 1.0)
}

pub fn fs(min: u16, max: u16) -> u16 {
    (min as f32 + scale() * (max as f32 - min as f32)) as u16
}

pub fn px(min: f32, max: f32) -> f32 {
    min + scale() * (max - min)
}

pub fn base() -> Color {
    Color::rgb(25.0, 23.0, 36.0)
}

pub fn surface() -> Color {
    Color::rgb(31.0, 29.0, 46.0)
}
pub fn overlay() -> Color {
    Color::rgb(38.0, 35.0, 58.0)
}

pub fn muted() -> Color {
    Color::rgb(110.0, 106.0, 134.0)
}

pub fn subtle() -> Color {
    Color::rgb(144.0, 140.0, 170.0)
}

pub fn text() -> Color {
    Color::rgb(224.0, 222.0, 244.0)
}

pub fn gold() -> Color {
    Color::rgb(246.0, 193.0, 119.0)
}
