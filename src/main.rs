use macroquad::prelude::*;

mod stats;
mod icon;

fn window_conf() -> Conf {
    Conf {
        window_title: "DVD".to_string(),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        icon: Some(icon::load()),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut image = load_image("dvd.png").await.unwrap();

    for pixel in image.get_image_data_mut() {
        *pixel = [255, 255, 255, pixel[3]];
    }

    let logo = Texture2D::from_image(&image);
    let mut stats = stats::Stats::load();

    let width = 150.0;
    let height = 90.0;

    let mut x = 100.0;
    let mut y = 100.0;
    let mut dx = 2.0;
    let mut dy = 2.0;

    let colors = [WHITE, RED, BLUE, GREEN, YELLOW, PINK, PURPLE, ORANGE];
    let mut color = 0;

    loop {
        clear_background(BLACK);

        x += dx;
        y += dy;

        let wall = x <= 0.0 || x + width >= screen_width();
        let floor = y <= 0.0 || y + height >= screen_height();

        if wall { dx = -dx; }
        if floor { dy = -dy; }

        if wall || floor {
            color = (color + 1) % colors.len();
        }

        draw_texture_ex(&logo, x, y, colors[color], DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            ..Default::default()
        });

        stats.update(wall, floor);

        next_frame().await;
    }
}
