use macroquad::prelude::*;
use serde::Deserialize;
use std::fs;

const DEFAULTS: &str = r##"{
    "window": {
        "width": 800,
        "height": 600,
        "fullscreen": false,
        "resizable": false
    },
    "logo": {
        "path": "dvd.png",
        "width": 150,
        "height": 90,
        "speed_x": 2.0,
        "speed_y": 2.0
    },
    "stats": {
        "visible": true,
        "save": true
    },
    "appearance": {
        "background": "#000000",
        "colors": [
            "#FFFFFF",
            "#FF0000",
            "#00FF00",
            "#0000FF",
            "#FFFF00",
            "#FF00FF"
        ]
    }
}"##;

#[derive(Deserialize)]
pub struct Config {
    pub window: WindowOptions,
    pub logo: LogoOptions,
    pub stats: StatsOptions,
    pub appearance: Appearance,
}

#[derive(Deserialize)]
pub struct WindowOptions {
    pub width: i32,
    pub height: i32,
    pub fullscreen: bool,
    pub resizable: bool,
}

#[derive(Deserialize)]
pub struct LogoOptions {
    pub path: String,
    pub width: f32,
    pub height: f32,
    pub speed_x: f32,
    pub speed_y: f32,
}

#[derive(Deserialize)]
pub struct StatsOptions {
    pub visible: bool,
    pub save: bool,
}

#[derive(Deserialize)]
pub struct Appearance {
    background: String,
    colors: Vec<String>,
}

fn color(hex: &str) -> Result<Color, String> {
    let digits = hex.trim_start_matches('#');

    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Invalid color {hex}"));
    }

    Ok(Color::from_hex(u32::from_str_radix(digits, 16).unwrap()))
}

pub struct Settings {
    pub config: Config,
    pub background: Color,
    pub colors: Vec<Color>,
    source: String,
    next_check: f64,
}

impl Settings {
    fn parse(source: &str) -> Result<Self, String> {
        let mut data: serde_json::Value = serde_json::from_str(DEFAULTS).unwrap();
        let edits: serde_json::Value = serde_json::from_str(source).map_err(|e| e.to_string())?;

        for (section, values) in edits.as_object().ok_or("Expected a JSON object")? {
            if let Some(group) = data.get_mut(section) {
                for (key, value) in values.as_object().ok_or("Expected a settings group")? {
                    group[key] = value.clone();
                }
            }
        }

        let config: Config = serde_json::from_value(data).map_err(|e| e.to_string())?;
        let logo = &config.logo;

        if config.window.width <= 0
            || config.window.height <= 0
            || logo.width <= 0.0
            || logo.height <= 0.0
            || logo.speed_x < 0.0
            || logo.speed_y < 0.0
        {
            return Err("Sizes must be positive and speeds cannot be negative".into());
        }

        let background = color(&config.appearance.background)?;

        let colors = config
            .appearance
            .colors
            .iter()
            .map(|s| color(s))
            .collect::<Result<Vec<_>, _>>()?;

        if colors.is_empty() {
            return Err("Add at least one logo color".into());
        }

        Ok(Self {
            config,
            background,
            colors,
            source: source.into(),
            next_check: 0.0,
        })
    }

    pub fn load() -> Self {
        let source = fs::read_to_string("config.json").unwrap_or_else(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                if let Err(err) = fs::write("config.json", DEFAULTS) {
                    eprintln!("{err}");
                }
            } else {
                eprintln!("{e}");
            }

            DEFAULTS.into()
        });

        Self::parse(&source).unwrap_or_else(|e| {
            eprintln!("Using defaults because config.json is invalid: {e}");
            Self::parse(DEFAULTS).unwrap()
        })
    }

    pub fn reload(&mut self) {
        if get_time() < self.next_check {
            return;
        }

        self.next_check = get_time() + 0.5;

        let Ok(source) = fs::read_to_string("config.json") else {
            return;
        };

        if source == self.source {
            return;
        }

        self.source = source;

        match Self::parse(&self.source) {
            Ok(new) => {
                self.config = new.config;
                self.background = new.background;
                self.colors = new.colors;
            }
            Err(e) => eprintln!("Keeping previous settings: {e}"),
        }
    }
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn config_defaults() {
        let c = Settings::parse(r#"{"logo":{"speed_x":4}}"#).unwrap();

        assert_eq!(c.config.logo.speed_x, 4.0);
        assert_eq!(c.config.logo.speed_y, 2.0);
        assert_eq!(c.config.window.width, 800);
        assert_eq!(c.colors.len(), 6);
    }

    #[test]
    fn invalid_options() {
        for s in [
            r#"{"appearance":{"colors":[]}}"#,
            r#"{"appearance":{"background":"bad"}}"#,
            r#"{"logo":{"width":0}}"#,
            "{",
        ] {
            assert!(Settings::parse(s).is_err());
        }
    }

    #[test]
    fn bundled_files() {
        Settings::parse(include_str!("../config.json")).unwrap();
        assert!(crate::icon::load("dvd.png").is_some());
    }

    #[test]
    fn bounces_once() {
        let (mut x, mut dx) = (649.0, 1.0);

        assert!(crate::advance(&mut x, &mut dx, 2.0, 650.0));
        assert_eq!((x, dx), (650.0, -1.0));
        assert!(!crate::advance(&mut x, &mut dx, 2.0, 650.0));
        assert_eq!(x, 648.0);
    }
}
