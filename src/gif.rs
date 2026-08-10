use std::io::BufReader;
use std::fs::File;
use image::imageops::FilterType;
use image::{DynamicImage, AnimationDecoder, Frame};
use image::codecs::gif::GifDecoder;
use anyhow::Result;

use crate::args::Scale;

pub struct GifStream {
    path: String,
    width: u32,
    height: u32,
    resize_filter: FilterType,
    frames: Option<Box<dyn Iterator<Item = Result<Frame, anyhow::Error>>>>,
}

impl GifStream {
    pub fn new(path: &str, width: u32, height: u32, scale: Scale) -> Result<Self> {
        let resize_filter = match scale {
            Scale::Nearest => FilterType::Nearest,
            Scale::Smooth => FilterType::Gaussian,
        };
        let mut stream = Self {
            path: path.to_string(),
            width,
            height,
            resize_filter,
            frames: None,
        };
        stream.reset()?;
        Ok(stream)
    }

    fn reset(&mut self) -> Result<()> {
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let decoder = GifDecoder::new(reader)?;
        let iter = decoder.into_frames().map(|res| res.map_err(Into::into));
        self.frames = Some(Box::new(iter));
        Ok(())
    }

pub fn next_frame(&mut self) -> Result<Option<(DynamicImage, f64)>> {
    loop {
        if let Some(frames) = &mut self.frames {
            if let Some(frame_res) = frames.next() {
                let frame = frame_res?;
                let img = DynamicImage::ImageRgba8(frame.buffer().clone())
                    .resize_exact(self.width, self.height, self.resize_filter);
                let (numer, denom) = frame.delay().numer_denom_ms();
                let secs = if denom > 0 && numer > 0 {
                    let s = numer as f64 / denom as f64 / 1000.0;
                    if s < 0.01 { 0.1 } else { s }
                } else {
                    0.1
                };
                return Ok(Some((img, secs)));
            } else {
                self.reset()?;
                continue;
            }
        } else {
            self.reset()?;
            continue;
        }
    }
}
}
