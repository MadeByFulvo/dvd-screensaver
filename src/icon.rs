use image::{RgbaImage, imageops};
use macroquad::miniquad::conf::Icon;

pub fn load(path: &str) -> Option<Icon> {
    let logo = image::open(path).ok()?;

    let resize = |size| {
        let resized = logo.thumbnail(size, size).to_rgba8();
        let mut canvas = RgbaImage::new(size, size);

        let x = (size - resized.width()) / 2;
        let y = (size - resized.height()) / 2;

        imageops::overlay(&mut canvas, &resized, x.into(), y.into());

        canvas.into_raw()
    };

    Some(Icon {
        small: resize(16).try_into().unwrap(),
        medium: resize(32).try_into().unwrap(),
        big: resize(64).try_into().unwrap(),
    })
}
