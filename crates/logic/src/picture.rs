//! Pictures: BOM's radar PNGs (indexed colour with see-through parts) and OpenStreetMap's tiles, read into plain
//! RGBA with the `png` crate, and BOM's layers drawn together into one picture under the rain and one over it, made
//! once per view (0.20.4's `Loaded.base`).

/// A picture as RGBA bytes, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its width.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// Four bytes a pixel.
    pub rgba: Vec<u8>,
}

/// The biggest picture read (BOM's are 512 × 512, tiles 256 × 256).
pub const MAX_SIDE: u32 = 4096;

/// Reads a PNG; None when it isn't one or is too big.
pub fn decode(bytes: &[u8]) -> Option<Picture> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let (w, h) = {
        let i = r.info();
        (i.width, i.height)
    };
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()];
    let f = r.next_frame(&mut buf).ok()?;
    let px = (w as usize) * (h as usize);
    let data = buf.get(..f.buffer_size())?;
    let rgba: Vec<u8> = match f.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .chunks_exact(3)
            .flat_map(|c| {
                [c.first(), c.get(1), c.get(2)]
                    .map(|v| v.copied().unwrap_or(0))
                    .into_iter()
                    .chain([255])
            })
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .chunks_exact(2)
            .flat_map(|c| {
                let g = c.first().copied().unwrap_or(0);
                [g, g, g, c.get(1).copied().unwrap_or(255)]
            })
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    (rgba.len() == px * 4).then_some(Picture {
        width: w,
        height: h,
        rgba,
    })
}

/// Draws `top` over `base` (scaled to `base`'s size, nearest pixel), its see-through parts letting `base` show.
pub fn over(base: &mut Picture, top: &Picture) {
    let (bw, bh) = (base.width as usize, base.height as usize);
    let (tw, th) = (top.width as usize, top.height as usize);
    if bw == 0 || bh == 0 || tw == 0 || th == 0 {
        return;
    }
    for y in 0..bh {
        let ty = y * th / bh;
        for x in 0..bw {
            let tx = x * tw / bw;
            let ti = (ty * tw + tx) * 4;
            let bi = (y * bw + x) * 4;
            let (Some(t), Some(b)) = (top.rgba.get(ti..ti + 4), base.rgba.get(bi..bi + 4)) else {
                continue;
            };
            let a = u32::from(t.get(3).copied().unwrap_or(0));
            if a == 0 {
                continue;
            }
            let ba = u32::from(b.get(3).copied().unwrap_or(0));
            let out_a = a + ba * (255 - a) / 255;
            let mut px = [0u8; 4];
            for c in 0..3 {
                let tc = u32::from(t.get(c).copied().unwrap_or(0));
                let bc = u32::from(b.get(c).copied().unwrap_or(0));
                let v = if out_a == 0 {
                    0
                } else {
                    (tc * a + bc * ba * (255 - a) / 255) / out_a
                };
                if let Some(p) = px.get_mut(c) {
                    *p = u8::try_from(v.min(255)).unwrap_or(255);
                }
            }
            px[3] = u8::try_from(out_a.min(255)).unwrap_or(255);
            if let Some(dst) = base.rgba.get_mut(bi..bi + 4) {
                dst.copy_from_slice(&px);
            }
        }
    }
}

/// Layers drawn together in order (the first sets the size); None when there are none.
pub fn stack(layers: &[Picture]) -> Option<Picture> {
    let (first, rest) = layers.split_first()?;
    let mut out = first.clone();
    for l in rest {
        over(&mut out, l);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::vector_bytes;

    #[test]
    fn reads_bom_and_draws_layers_together() {
        let p = decode(&vector_bytes("IDR1063.T.202612140814.png")).unwrap();
        assert_eq!((p.width, p.height), (512, 512));
        assert!(p.rgba.chunks(4).any(|c| c[3] == 0), "see-through parts");
        let solid = Picture {
            width: 2,
            height: 2,
            rgba: vec![10, 20, 30, 255].repeat(4),
        };
        let mut s = stack(&[solid.clone(), p]).unwrap();
        assert_eq!((s.width, s.height), (2, 2));
        let half = Picture {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 0],
        };
        let before = s.clone();
        over(&mut s, &half);
        assert_eq!(s, before, "see-through leaves it");
        let mut white = solid.clone();
        over(
            &mut white,
            &Picture {
                width: 1,
                height: 1,
                rgba: vec![255, 255, 255, 255],
            },
        );
        assert_eq!(&white.rgba[..4], &[255, 255, 255, 255]);
        assert!(decode(b"not a png").is_none());
    }
}
