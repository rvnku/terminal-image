use std::io::{Write, stdout};
use std::time::{Duration, Instant};
use anyhow::Result;
use image::{DynamicImage, GenericImageView};

use crate::input::{handle_animation_input, wait_for_exit};
use crate::utils::{color4block, color4semiblock};
use crate::media::load_static_image;
use crate::args::Scale;
use crate::video::VideoStream;
use crate::gif::GifStream;

pub fn render_frame(image: &DynamicImage, cols: u16, rows: u16, depth: u8, alternate: bool) -> String {
    let (width, height) = image.dimensions();
    let top = (rows as u32 - height / 2) / 2;
    let left = (cols as u32 - width) / 2;
    let rgba = image.to_rgba8();

    let mut lines = Vec::with_capacity(rows as usize);
    if alternate {
        for _ in 0..top {
            lines.push(" ".repeat((left + width) as usize));
        }
    }

    for y in (0..height).step_by(2) {
        let mut line = " ".repeat(left as usize);
        for x in 0..width {
            let [r1, g1, b1, a1] = rgba.get_pixel(x, y).0;
            let [r2, g2, b2, a2] = if y + 1 < height { rgba.get_pixel(x, y + 1).0 } else { [0u8; 4] };
            let (c0, c1, c2) = ((0, 0, 0), (r1, g1, b1), (r2, g2, b2));

            if a1 < depth && a2 < depth {
                line += &color4block(c0, ' ', false);
            } else if a1 < depth {
                line += &color4semiblock(c2, c0, '▄');
            } else if a2 < depth {
                line += &color4semiblock(c1, c0, '▀');
            } else {
                if c1 == c2 {
                    line += &color4block(c1, '█', true);
                } else if c2 == c0 {
                    line += &color4semiblock(c2, c1, '▄');
                } else {
                    line += &color4semiblock(c1, c2, '▀');
                }
            }
        }
        line += "\x1b[0m";
        lines.push(line);
    }
    if alternate {
        for _ in 0..(rows as u32 - top - height / 2) {
            lines.push(String::new());
        }
    }
    lines.join("\r\n")
}

pub fn show_static(path: &str, width: u16, height: u16, cols: u16, rows: u16, scale: Scale, depth: u8, alternate: bool) -> Result<()> {
    let image = load_static_image(path, width, height, scale)?;
    print!("{}", render_frame(&image, cols, rows, depth, alternate));
    stdout().flush()?;
    wait_for_exit()
}

fn show_animation_generic<F>(mut next_frame: F, cols: u16, rows: u16, depth: u8, alternate: bool, height: u16) -> Result<()>
where
    F: FnMut() -> Result<Option<(DynamicImage, f64)>>,
{
    let (mut current_frame, _) = match next_frame()? {
        Some((img, dur)) => (img, dur),
        None => anyhow::bail!("No frames in animation"),
    };

    let mut paused = false;
    let mut pause_start = Instant::now();
    let mut next_time = Instant::now();

    loop {
        if handle_animation_input(&mut paused, &mut next_time, &mut pause_start) {
            return Ok(());
        }

        if !paused && Instant::now() >= next_time {
            print!("{}\x1b[{}A\r", render_frame(&current_frame, cols, rows, depth, alternate), (height - 2) / 2);
            stdout().flush()?;

            if let Some((img, dur)) = next_frame()? {
                current_frame = img;
                next_time += Duration::from_secs_f64(dur);
            } else {
                break;
            }
        }

        std::thread::sleep(Duration::from_millis(1));
    }

    Ok(())
}

pub fn show_animation(path: &str, width: u16, height: u16, cols: u16, rows: u16, scale: Scale, depth: u8, alternate: bool) -> Result<()> {
    let mut stream = GifStream::new(path, width as u32, height as u32, scale)?;
    show_animation_generic(
        || stream.next_frame().map_err(Into::into),
        cols,
        rows,
        depth,
        alternate,
        height,
    )
}

pub fn show_video(path: &str, width: u16, height: u16, cols: u16, rows: u16, scale: Scale, depth: u8, alternate: bool) -> Result<()> {
    let mut stream = VideoStream::new(path, width as u32, height as u32, scale)?;
    let frame_duration = Duration::from_secs_f64(1.0 / stream.fps);

    let mut next_frame_fn = || -> Result<Option<(DynamicImage, f64)>> {
        if let Some(frame) = stream.next_frame()? {
            return Ok(Some((frame, frame_duration.as_secs_f64())));
        } else {
            stream.reset();
            if let Some(frame) = stream.next_frame()? {
                return Ok(Some((frame, frame_duration.as_secs_f64())));
            }
            Ok(None)
        }
    };

    show_animation_generic(&mut next_frame_fn, cols, rows, depth, alternate, height)
}
