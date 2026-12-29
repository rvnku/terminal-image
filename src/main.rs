mod args;
mod terminal;
mod media;
mod render;
mod utils;
mod input;
mod video;
mod gif;

use clap::Parser;
use anyhow::Result;

use crate::args::Args;
use crate::render::{show_animation, show_static, show_video};
use crate::terminal::{Terminal, get_terminal_size};
use crate::media::{MediaType, compute_media_size, detect_media_type};

fn main() -> Result<()> {
    let args = Args::parse();
    let media_type = detect_media_type(&args.path)?;
    let (cols, rows) = get_terminal_size();
    let (width, height) = compute_media_size(media_type, &args.path, args.width, args.height, cols, rows)?;

    let _terminal = Terminal::new(args.alternate)?;
    match media_type {
        MediaType::Image => show_static(&args.path, width, height, cols, rows, args.scale, args.depth, args.alternate)?,
        MediaType::Gif => show_animation(&args.path, width, height, cols, rows, args.scale, args.depth, args.alternate)?,
        MediaType::Video => show_video(&args.path, width, height, cols, rows, args.scale, args.depth, args.alternate)?,
    }

    Ok(())
}
