//! Drawing a chart and encoding it as PNG at the output size.

use plotters::prelude::*;

use super::{
    bars::draw_bars,
    font::register_chart_font,
    frame::header,
    lines::draw_lines,
    map::draw_map,
    spec::{ChartData, ChartSpec},
    style::{BACKGROUND, HEIGHT, SS, WIDTH},
};

pub fn render(spec: &ChartSpec) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    register_chart_font().map_err(std::io::Error::other)?;
    let (w, h) = (WIDTH as usize * SS as usize, HEIGHT as usize * SS as usize);
    let mut pixels = vec![0u8; w * h * 3];
    {
        let area =
            BitMapBackend::with_buffer(&mut pixels, (w as u32, h as u32)).into_drawing_area();
        area.fill(&BACKGROUND)?;
        header(&area, spec)?;
        match &spec.data {
            ChartData::Map(values) => draw_map(&area, spec, values)?,
            ChartData::Bar(items) => draw_bars(&area, spec, items)?,
            ChartData::Line(series) => draw_lines(&area, spec, series)?,
        }
        area.present()?;
    }
    encode(&downsample(&pixels, w, h))
}

pub(super) fn downsample(pixels: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (ow, oh, f) = (w / SS as usize, h / SS as usize, SS as usize);
    let mut out = vec![0u8; ow * oh * 3];
    for y in 0..oh {
        for x in 0..ow {
            for c in 0..3 {
                let mut sum = 0u32;
                for dy in 0..f {
                    for dx in 0..f {
                        sum += u32::from(pixels[((y * f + dy) * w + x * f + dx) * 3 + c]);
                    }
                }
                out[(y * ow + x) * 3 + c] = (sum / (f * f) as u32) as u8;
            }
        }
    }
    out
}

pub(super) fn encode(pixels: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    drop(writer);
    Ok(bytes)
}
