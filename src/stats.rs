use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Default, Serialize, Deserialize)]
pub struct Stats {
    hit: u64,
    corners: u64,
    time: f64,
}

impl Stats {
    pub fn load() -> Self {
        let data = fs::read_to_string("stats.json").unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    }

    fn save(&self) {
        let data = serde_json::to_string_pretty(self).unwrap();

        if let Err(error) = fs::write("stats.json", data) {
            eprintln!("Failed to save stats: {error}");
        }
    }

    pub fn update(&mut self, wall: bool, floor: bool) {
        let previous = self.time as u64;

        self.time += get_frame_time() as f64;

        if wall || floor {
            self.hit += 1;
        }

        if wall && floor {
            self.corners += 1;
        }

        // save every second and on every hit
        if self.time as u64 != previous || wall || floor {
            self.save();
        }

        // format the timer
        let seconds = self.time as u64;
        let hours = seconds / 3600;
        let minutes = seconds / 60 % 60;
        let seconds = seconds % 60;

        let text = format!(
            "hit {}     corners {}     time {:02}:{:02}:{:02}",
            self.hit, self.corners, hours, minutes, seconds
        );

        // center the stats
        let size = measure_text(&text, None, 22, 1.0);
        let x = (screen_width() - size.width) / 2.0;

        draw_rectangle(x - 12.0, 8.0, size.width + 24.0, 32.0, BLACK);
        draw_text(&text, x, 31.0, 22.0, LIGHTGRAY);
    }
}
