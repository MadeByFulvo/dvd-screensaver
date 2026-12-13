use config::Settings;
use macroquad::prelude::*;

mod config;
mod icon;
mod stats;

fn window_conf() -> Conf {
    let config = Settings::load().config;
    Conf {
        window_title: "DVD".into(),
        window_width: config.window.width,
        window_height: config.window.height,
        window_resizable: config.window.resizable,
        fullscreen: config.window.fullscreen,
        icon: icon::load(&config.logo.path),
        ..Default::default()
    }
}

fn advance(position: &mut f32, direction: &mut f32, speed: f32, limit: f32) -> bool {
    if limit <= 0.0 {
        *position = 0.0;
        return false;
    }
    *position = position.clamp(0.0, limit);
    if speed == 0.0 {
        return false;
    }
    *position += speed * *direction;
    if *position <= 0.0 || *position >= limit {
        *position = position.clamp(0.0, limit);
        *direction = -*direction;
        return true;
    }
    false
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut settings = Settings::load();
    let mut stats = stats::Stats::load();
    let mut image = load_image(&settings.config.logo.path)
        .await
        .unwrap_or_else(|e| {
            eprintln!("Could not load logo: {e}. Using dvd.png");
            Image::from_file_with_format(include_bytes!("../dvd.png"), None).unwrap()
        });
    for pixel in image.get_image_data_mut() {
        *pixel = [255, 255, 255, pixel[3]];
    }
    let logo = Texture2D::from_image(&image);
    let (mut x, mut y) = (100.0, 100.0);
    let (mut dx, mut dy) = (1.0, 1.0);
    let mut color = 0;

    loop {
        settings.reload();
        clear_background(settings.background);

        let options = &settings.config.logo;
        let width = options.width.min(screen_width());
        let height = options.height.min(screen_height());
        let wall = advance(&mut x, &mut dx, options.speed_x, screen_width() - width);
        let floor = advance(&mut y, &mut dy, options.speed_y, screen_height() - height);

        if wall || floor {
            color += 1;
        }
        color %= settings.colors.len();

        let style = DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            ..Default::default()
        };
        draw_texture_ex(&logo, x, y, settings.colors[color], style);
        stats.update(wall, floor, &settings.config.stats, settings.background);
        next_frame().await;
    }
}
