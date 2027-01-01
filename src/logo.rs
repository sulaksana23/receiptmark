use std::io::Cursor;

/// Dots per character: both 58 mm and 80 mm printers use a 12-dot font.
const DOTS_PER_COLUMN: usize = 12;
/// About 25 mm, so a square logo stays a header instead of filling the paper.
const MAX_HEIGHT: usize = 200;
const MAX_PIXELS: usize = 16_000_000;

/// A picture for the top of a receipt, kept in shades of grey.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logo {
    width: usize,
    height: usize,
    /// One byte per pixel, 0 for black and 255 for white.
    grey: Vec<u8>,
}

/// Printed dots, `true` for black.
pub(crate) struct Raster {
    pub width: usize,
    pub height: usize,
    pub dots: Vec<bool>,
}

impl Logo {
    /// Read a PNG picture. Transparent parts become white paper.
    pub fn from_png(bytes: &[u8]) -> Result<Logo, String> {
        let broken = |error: png::DecodingError| format!("not a readable PNG picture: {error}");

        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(broken)?;
        let (width, height) = (reader.info().width as usize, reader.info().height as usize);
        if width.saturating_mul(height) > MAX_PIXELS {
            return Err("this picture is too large; use one under 16 megapixels".into());
        }

        let size = reader.output_buffer_size().ok_or("this picture is too large")?;
        let mut data = vec![0; size];
        let frame = reader.next_frame(&mut data).map_err(broken)?;
        let channels = frame.color_type.samples();
        let grey = data[..frame.buffer_size()]
            .chunks_exact(channels)
            .map(|pixel| {
                let (shade, alpha) = match *pixel {
                    [l] => (u32::from(l), 255),
                    [l, a] => (u32::from(l), u32::from(a)),
                    [r, g, b] => (luma(r, g, b), 255),
                    [r, g, b, a] => (luma(r, g, b), u32::from(a)),
                    _ => (255, 255),
                };
                ((shade * alpha + 255 * (255 - alpha)) / 255) as u8
            })
            .collect();

        Ok(Logo { width, height, grey })
    }

    /// Shrink to fit the paper, never enlarge, then turn greys into dots.
    pub(crate) fn raster(&self, columns: usize) -> Raster {
        let max_width = columns * DOTS_PER_COLUMN;
        let (mut width, mut height) = (self.width, self.height);
        if width > max_width {
            height = (height * max_width / width).max(1);
            width = max_width;
        }
        if height > MAX_HEIGHT {
            width = (width * MAX_HEIGHT / height).max(1);
            height = MAX_HEIGHT;
        }

        let mut shades: Vec<i32> = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                shades.push(self.average(x, y, width, height));
            }
        }

        // Floyd-Steinberg: pass each rounding error on, so greys keep their tone.
        let mut dots = vec![false; width * height];
        for y in 0..height {
            for x in 0..width {
                let at = y * width + x;
                let black = shades[at] < 128;
                dots[at] = black;
                let error = shades[at] - if black { 0 } else { 255 };
                if x + 1 < width {
                    shades[at + 1] += error * 7 / 16;
                }
                if y + 1 < height {
                    if x > 0 {
                        shades[at + width - 1] += error * 3 / 16;
                    }
                    shades[at + width] += error * 5 / 16;
                    if x + 1 < width {
                        shades[at + width + 1] += error / 16;
                    }
                }
            }
        }

        Raster { width, height, dots }
    }

    /// The mean shade of the source pixels behind one dot.
    fn average(&self, x: usize, y: usize, width: usize, height: usize) -> i32 {
        let (left, top) = (x * self.width / width, y * self.height / height);
        let right = ((x + 1) * self.width / width).max(left + 1);
        let bottom = ((y + 1) * self.height / height).max(top + 1);
        let total: usize = (top..bottom)
            .flat_map(|row| &self.grey[row * self.width + left..row * self.width + right])
            .map(|&shade| usize::from(shade))
            .sum();
        (total / ((right - left) * (bottom - top))) as i32
    }
}

fn luma(r: u8, g: u8, b: u8) -> u32 {
    (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000
}
