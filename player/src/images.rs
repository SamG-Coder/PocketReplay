//! Normalize old external image formats only inside the player's virtual disk.
//! The archive and the recovered project keep the original bytes.
use instance_format::IncludedFile;
use std::io::Cursor;

fn encode(w: u32, h: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    let mut out = vec![];
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.write_header().ok()?.write_image_data(pixels).ok()?;
    }
    Some(out)
}
fn pixels(data: &[u8], limit: usize) -> Option<(u32, u32, Vec<u8>)> {
    if data.starts_with(&[0xff, 0xd8, 0xff]) {
        use zune_jpeg::zune_core::{
            bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions,
        };
        let options = DecoderOptions::default()
            .set_max_width(16384)
            .set_max_height(16384)
            .jpeg_set_out_colorspace(ColorSpace::RGBA);
        let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(data), options);
        decoder.decode_headers().ok()?;
        let (w, h) = decoder.output_dimensions()?;
        let size = w.checked_mul(h)?.checked_mul(4)?;
        if size == 0 || size > limit || decoder.output_buffer_size()? != size {
            return None;
        }
        let rgba = decoder.decode().ok()?;
        return (rgba.len() == size).then_some((w as u32, h as u32, rgba));
    }
    // Legacy background_add accepts GIF. Decode the first displayed frame
    // on the logical screen, including palette transparency and offsets.
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        options.check_frame_consistency(true);
        options.set_memory_limit(gif::MemoryLimit::Bytes(std::num::NonZeroU64::new(
            limit as u64,
        )?));
        let mut reader = options.read_info(data).ok()?;
        let (w, h) = (usize::from(reader.width()), usize::from(reader.height()));
        if w == 0 || h == 0 || w * h > limit / 4 {
            return None;
        }
        let frame = reader.read_next_frame().ok()??;
        let stride = usize::from(frame.width) * 4;
        if stride == 0 || frame.height == 0 {
            return None;
        }
        let mut canvas = vec![0; w * h * 4];
        for (line, row) in frame.buffer.chunks_exact(stride).enumerate() {
            let begin = ((line + usize::from(frame.top)) * w + usize::from(frame.left)) * 4;
            canvas.get_mut(begin..begin + stride)?.copy_from_slice(row);
        }
        return Some((w as u32, h as u32, canvas));
    }
    if data.starts_with(b"\x89PNG") {
        if data.get(25) != Some(&3) {
            return None;
        }
        let mut dec = png::Decoder::new(Cursor::new(data));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut r = dec.read_info().ok()?;
        let size = r.output_buffer_size()?;
        if size > limit {
            return None;
        }
        let mut out = vec![0; size];
        let info = r.next_frame(&mut out).ok()?;
        if info.color_type != png::ColorType::Rgba {
            return None;
        }
        return Some((info.width, info.height, out));
    }
    // Uncompressed 24/32-bit true-colour TGA, all four origin conventions.
    if data.len() < 18 || data[1] != 0 || data[2] != 2 || !matches!(data[16], 24 | 32) {
        return None;
    }
    let w = u16::from_le_bytes([data[12], data[13]]) as usize;
    let h = u16::from_le_bytes([data[14], data[15]]) as usize;
    if w == 0 || h == 0 || w * h > limit / 4 {
        return None;
    }
    let stride = (data[16] / 8) as usize;
    let src = data.get(18 + data[0] as usize..)?.get(..w * h * stride)?;
    let mut out = vec![0; w * h * 4];
    for (n, p) in src.chunks_exact(stride).enumerate() {
        let x = if data[17] & 16 == 0 {
            n % w
        } else {
            w - 1 - n % w
        };
        let y = if data[17] & 32 == 0 {
            h - 1 - n / w
        } else {
            n / w
        };
        let off = (y * w + x) * 4;
        out[off..off + 4].copy_from_slice(&[p[2], p[1], p[0], p.get(3).copied().unwrap_or(255)]);
    }
    Some((w as u32, h as u32, out))
}
pub fn normalize(files: &mut [IncludedFile]) {
    let mut limit = 128 * 1024 * 1024;
    for file in files {
        let name = file.file_name.to_ascii_lowercase();
        if ![".tga", ".png", ".gif", ".jpg", ".jpeg"]
            .iter()
            .any(|ext| name.ends_with(ext))
        {
            continue;
        }
        let Some(data) = &file.data else {
            continue;
        };
        if let Some((w, h, buf)) = pixels(data, limit) {
            limit -= buf.len();
            if let Some(image) = encode(w, h, &buf) {
                file.original_size = image.len() as i32;
                file.data = Some(image);
            }
        }
    }
}
#[test]
fn gif_background_respects_offset_and_size_limit() {
    let mut bytes = vec![];
    {
        let mut enc = gif::Encoder::new(&mut bytes, 3, 2, &[0, 0, 0, 10, 40, 70]).unwrap();
        let frame = gif::Frame {
            left: 1,
            top: 1,
            width: 2,
            height: 1,
            transparent: Some(0),
            buffer: std::borrow::Cow::Borrowed(&[1, 0]),
            ..Default::default()
        };
        enc.write_frame(&frame).unwrap();
    }
    assert!(pixels(&bytes, 23).is_none());
    let (w, h, rgba) = pixels(&bytes, 24).unwrap();
    assert_eq!((w, h), (3, 2));
    assert_eq!(&rgba[16..], &[10, 40, 70, 255, 0, 0, 0, 0]);
}
#[test]
fn bottom_up_bgra() {
    let mut input = vec![0; 18];
    input[2] = 2;
    input[12] = 1;
    input[14] = 2;
    input[16] = 32;
    input.extend([1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(pixels(&input, 8).unwrap().2, [7, 6, 5, 8, 3, 2, 1, 4]);
    assert!(pixels(&input, 7).is_none());
    assert!(pixels(&input[..25], 8).is_none());
}
#[test]
fn indexed_png() {
    let mut bytes = vec![];
    {
        let mut writer = png::Encoder::new(&mut bytes, 1, 1);
        writer.set_color(png::ColorType::Indexed);
        writer.set_palette(vec![50, 60, 70]);
        writer
            .write_header()
            .unwrap()
            .write_image_data(&[0])
            .unwrap();
    }
    let mut files = [IncludedFile {
        file_name: "Test.png".to_string(),
        data: Some(bytes),
        ..Default::default()
    }];
    normalize(&mut files);
    assert_eq!(files[0].data.as_ref().unwrap()[25], 6);
}
