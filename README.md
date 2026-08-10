# Terminal Image Viewer

A terminal-based media player that renders images, GIFs, and videos using Unicode half‑blocks (`▀`, `▄`, `█`) with 24‑bit ANSI color support. It scales the media to fit the terminal size, preserves aspect ratio, and provides smooth playback with interactive controls.

---

![](assets/example.png)

---

## Features

- **Static images** – PNG, JPEG, WebP, BMP, TIFF, etc. (any format supported by `image` crate)
- **Animated GIFs** – frame‑by‑frame playback with correct timing (even for broken/zero‑delay GIFs)
- **Video** – MP4, AVI, MOV, MKV, WEBM, etc. (via FFmpeg)
- **True color** – uses 24‑bit ANSI escape codes for accurate color reproduction
- **Smart scaling** – media is scaled to fit the terminal window (full width or height) while preserving aspect ratio
- **Interactive controls**:
  - `Space` – pause/resume animation (GIF/Video)
  - `q` / `Q` – quit
  - `Enter` – quit
  - `Ctrl+C` – quit and restore terminal
- **Low memory footprint** – video and GIF are streamed, not fully loaded into memory
- **Transparency support** – semi‑transparent pixels are rendered as half‑blocks with black background (Kitty transparent background compatible)

---

## Installation

### Prerequisites

- **Rust** (1.70 or later)
- **FFmpeg** (system libraries) – required for video playback

#### Install FFmpeg

| OS                   | Command                                                                        |
| -------------------- | ------------------------------------------------------------------------------ |
| **Ubuntu/Debian**    | `sudo apt install libavcodec-dev libavformat-dev libavutil-dev libswscale-dev` |
| **Fedora**           | `sudo dnf install ffmpeg-devel`                                                |
| **Arch Linux**       | `sudo pacman -S ffmpeg`                                                        |
| **macOS (Homebrew)** | `brew install ffmpeg`                                                          |
| **Windows (MSYS2)**  | `pacman -S mingw-w64-x86_64-ffmpeg`                                            |

### Build from source

```bash
git clone https://github.com/rvnku/terminal-image.git
cd terminal-image
cargo build --release
```

The binary will be at `target/release/img`.

---

## Usage

```bash
./img [OPTIONS] <PATH>
```

### Options

| Flag                    | Description                                 | Default         |
| ----------------------- | ------------------------------------------- | --------------- |
| `-w, --width <WIDTH>`   | The maximum number of chacracters in width  | terminal width  |
| `-h, --height <HEIGHT>` | The maximum number of semi-blocks in height | terminal height |
| `-s, --scale <SCALE>`   | The scale method: `nearest` or `smooth`     | `smooth`        |
| `-d, --depth <DEPTH>`   | Depth for opacity (0‑255)                   | `1`             |
| `-?, --help`            | Show this message                           |                 |
| `-v, --version`         | Print version                               |                 |

### Examples

```bash
# Display a static image
./img photo.jpg

# Play a GIF with nearest scaling
./img animation.gif --scale nearest

# Play a video with custom dimensions
./img video.mp4 --width 80 --height 24

# Use a higher transparency threshold (more transparent pixels are showed)
./img logo.png --depth 128
```

---

## Controls

| Key                            | Action                     |
| ------------------------------ | -------------------------- |
| `Space`                        | Pause / resume (GIF/Video) |
| `q` / `Q` / `Enter` / `Ctrl+C` | Quit and restore terminal  |

---

## How It Works

1. **Media detection** – uses MIME‑type detection (via `mimetype-detector`) to identify the file type, independent of file extension.
2. **Dimension calculation** – computes the optimal display size based on terminal dimensions and user‑provided limits, preserving aspect ratio.
3. **Rendering pipeline**:
   - **Static images**: decoded with `image` crate, scaled once, converted to ANSI strings.
   - **GIF**: streamed frame‑by‑frame using `image`'s `GifDecoder`, scaled per frame, displayed with correct timing.
   - **Video**: streamed via FFmpeg, each frame scaled directly during decoding (using `sws_scale`), then rendered.
4. **Terminal output** – uses raw mode and alternate screen (via `crossterm`) for responsive input and clean exit.

---

## Performance Considerations

- **GIF** – frames are decoded and scaled on‑the‑fly, not stored in memory.
- **Video** – also streamed; only one frame is held at a time.
- **Scaling** – `nearest` (fast, pixelated) or `smooth` (slower, smoother) can be chosen.
- **Rendering** – ANSI string construction is optimized to minimize allocation.

---

## Dependencies

- `image` – decoding static images and GIFs
- `ffmpeg-next` – video decoding (FFmpeg bindings)
- `crossterm` – terminal handling (raw mode, size, input)
- `mimetype-detector` – file type detection
- `anyhow` – error handling
- `clap` – command‑line parsing

---

## Known Limitations

- **Terminal compatibility** – requires true‑color support (most modern terminals like Kitty, iTerm2, WezTerm, GNOME Terminal, Windows Terminal).
- **Video codecs** – depends on system FFmpeg; format support matches your FFmpeg installation.
- **Very large videos** – may take a moment to start; memory usage is minimal but decoding speed depends on CPU.
- **APNG** – currently treated as static image (only first frame displayed). Support can be added if needed.

---

## Contributing

Issues and pull requests are welcome! Please ensure your code follows the existing style and includes appropriate tests (if applicable).

---

## License

MIT License – see [LICENSE](LICENSE) for details.

---

## Acknowledgements

- Inspired by terminal‑based image viewers like `tiv`, `chafa`, and `libsixel`.
- Built with Rust and the fantastic ecosystem of crates.

```

```
