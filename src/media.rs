use image::imageops::FilterType;
use image::{DynamicImage, ImageReader};
use mimetype_detector::detect_file;
use ffmpeg_next as ffmpeg;
use anyhow::Result;

use crate::args::Scale;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum MediaType {
    Gif,
    Image,
    Video,
}

pub fn detect_media_type(path: &str) -> Result<MediaType> {
    let mime = detect_file(path)?.mime();
    match mime {
        "image/gif" => Ok(MediaType::Gif),
        mime if mime.starts_with("image/") => Ok(MediaType::Image),
        mime if mime.starts_with("video/") => Ok(MediaType::Video),
        _ => anyhow::bail!("Unknown media type of file: {}", path),
    }
}

pub fn compute_media_size(media_type: MediaType, path: &str, max_w: Option<u16>, max_h: Option<u16>, cols: u16, rows: u16) -> Result<(u16, u16)> {
    let max_w = cols.min(max_w.unwrap_or(u16::MAX));
    let max_h = (rows * 2).min(max_h.unwrap_or(u16::MAX));
    let (w, h) = get_media_dimensions(media_type, path)?;

    let scale = (max_w as f64 / w as f64).min(max_h as f64 / h as f64);
    let new_w = (w as f64 * scale) as u16;
    let new_h = (h as f64 * scale) as u16;

    Ok((new_w.max(1), new_h.max(1)))
}

pub fn get_media_dimensions(media_type: MediaType, path: &str) -> Result<(u32, u32)> {
    match media_type {
        MediaType::Gif | MediaType::Image => {
            let render = ImageReader::open(path)?;
            Ok(render.into_dimensions()?)
        }
        MediaType::Video => {
            ffmpeg::init()?;
            let ictx = ffmpeg::format::input(path)?;
            let stream = ictx
                .streams()
                .best(ffmpeg::media::Type::Video)
                .ok_or_else(|| anyhow::anyhow!("No video stream"))?;
            let params = stream.parameters();
            let context = ffmpeg::codec::context::Context::from_parameters(params)?;
            let decoder = context.decoder().video()?;
            Ok((decoder.width(), decoder.height()))
        }
    }
}

pub fn load_static_image(path: &str, width: u16, height: u16, scale: Scale) -> Result<DynamicImage> {
    let image = ImageReader::open(path)?.decode()?;
    let filter = match scale {
        Scale::Nearest => FilterType::Nearest,
        Scale::Smooth => FilterType::Gaussian,
    };
    Ok(image.resize_exact(width as u32, height as u32, filter))
}
