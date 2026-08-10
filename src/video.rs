use anyhow::Result;
use ffmpeg_next as ffmpeg;
use image::{DynamicImage, ImageBuffer, Rgba};
use crate::args::Scale;

pub struct VideoStream {
    decoder: ffmpeg::decoder::Video,
    sws: ffmpeg::software::scaling::Context,
    pub fps: f64,
    packets: Vec<ffmpeg::Packet>,
    packet_index: usize,
}

impl VideoStream {
    pub fn new(path: &str, target_w: u32, target_h: u32, scale: Scale) -> Result<Self> {
        ffmpeg::init()?;
        let mut ictx = ffmpeg::format::input(path)?;
        let stream = ictx
            .streams()
            .best(ffmpeg::media::Type::Video)
            .ok_or_else(|| anyhow::anyhow!("No video stream"))?;
        let stream_idx = stream.index();

        let decoder = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?
            .decoder()
            .video()?;

        let (orig_w, orig_h) = (decoder.width(), decoder.height());

        let avg_fps = stream.avg_frame_rate();
        let fps = if avg_fps.numerator() > 0 && avg_fps.denominator() > 0 {
            avg_fps.numerator() as f64 / avg_fps.denominator() as f64
        } else {
            25.0
        };

        let flags = match scale {
            Scale::Nearest => ffmpeg::software::scaling::Flags::LANCZOS,
            Scale::Smooth => ffmpeg::software::scaling::Flags::GAUSS,
        };

        let sws = ffmpeg::software::scaling::Context::get(
            decoder.format(),
            orig_w,
            orig_h,
            ffmpeg::util::format::Pixel::RGB24,
            target_w,
            target_h,
            flags,
        )?;

        let mut packets = Vec::new();
        for (_, packet) in ictx.packets() {
            if packet.stream() == stream_idx {
                packets.push(packet);
            }
        }

        Ok(Self {
            decoder,
            sws,
            fps,
            packets,
            packet_index: 0,
        })
    }

    pub fn next_frame(&mut self) -> Result<Option<DynamicImage>> {
        while self.packet_index < self.packets.len() {
            let packet = &self.packets[self.packet_index];
            self.packet_index += 1;

            self.decoder.send_packet(packet)?;
            let mut decoded = ffmpeg::frame::Video::empty();
            if self.decoder.receive_frame(&mut decoded).is_ok() {
                let mut rgb = ffmpeg::frame::Video::empty();
                self.sws.run(&decoded, &mut rgb)?;

                let w = rgb.width();
                let h = rgb.height();
                let data = rgb.data(0);
                let stride = rgb.stride(0) as usize;

                let mut buffer = ImageBuffer::<Rgba<u8>, _>::new(w, h);
                for y in 0..h {
                    for x in 0..w {
                        let off = (y as usize) * stride + (x as usize) * 3;
                        buffer.put_pixel(x, y, Rgba([data[off], data[off + 1], data[off + 2], 255]));
                    }
                }
                return Ok(Some(DynamicImage::ImageRgba8(buffer)));
            }
        }
        Ok(None)
    }

    pub fn reset(&mut self) {
        self.packet_index = 0;
        self.decoder.flush();
    }
}
