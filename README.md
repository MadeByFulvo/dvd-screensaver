<p align="center">
  <img src="./dvd-screensaver.gif" width="600">
</p>

[Download for Windows](https://github.com/MadeByFulvo/dvd-screensaver/releases/latest/download/rust-dvd.zip) or [build from source](#installation).

### Dependencies
> [macroquad](https://crates.io/crates/macroquad) for graphics and window management
> [serde](https://crates.io/crates/serde) for data serialization
> [serde_json](https://crates.io/crates/serde_json) for JSON storage
> [image](https://crates.io/crates/image) for image processing

### Installation
> Make sure you have [Rust](https://rustup.rs/) installed.

```bash
git clone https://github.com/MadeByFulvo/dvd-screensaver.git
cd dvd-screensaver
cargo run --release
```

> Cargo will automatically download all dependencies, compile and launch the window.

### Configuration
Customize the screensaver through [config.json](./config.json). Changes are automatically applied every 0.5 seconds, except for window settings and the logo path, which require a restart.

| Setting | Default | Description |
| :--- | :--- | :--- |
| `window.width` | `800` | Window width in pixels |
| `window.height` | `600` | Window height in pixels |
| `window.fullscreen` | `false` | Enable fullscreen |
| `window.resizable` | `false` | Allow window resizing |
| `logo.path` | `dvd.png` | Path to the logo image |
| `logo.width` | `150` | Logo width in pixels |
| `logo.height` | `90` | Logo height in pixels |
| `logo.speed_x` | `2.0` | Horizontal speed per frame |
| `logo.speed_y` | `2.0` | Vertical speed per frame |
| `stats.visible` | `true` | Display statistics |
| `stats.save` | `true` | Save statistics between sessions |
| `appearance.background` | `#000000` | Background color |
| `appearance.colors` | Array | Logo colors cycled on impact |

colors use six-digit hexadecimal values. missing settings fall back to their defaults.

Delete `config.json` and restart the application to restore the default configuration.
