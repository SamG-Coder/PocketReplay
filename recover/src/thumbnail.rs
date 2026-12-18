//! Static room thumbnails. No creation code, GML or audio runs here.
use instance_format::{Project, RgbaImage, Room};
use wasm_bindgen::prelude::*;
const W: i32 = 320;
const H: i32 = 200;

struct Preview {
    pixels: Vec<u8>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    budget: usize,
}
impl Preview {
    fn image(
        &mut self,
        img: &RgbaImage,
        at: (i32, i32),
        src: (i32, i32),
        size: (i32, i32),
        tile: (bool, bool),
        stretch: bool,
    ) {
        let (iw, ih) = (img.width as i32, img.height as i32);
        if iw <= 0 || ih <= 0 || size.0 <= 0 || size.1 <= 0 || self.budget == 0 {
            return;
        }
        let x = if tile.0 {
            0
        } else {
            (((at.0 as i64 - self.x as i64) * W as i64) / self.w as i64).clamp(0, W as i64) as i32
        };
        let y = if tile.1 {
            0
        } else {
            (((at.1 as i64 - self.y as i64) * H as i64) / self.h as i64).clamp(0, H as i64) as i32
        };
        for j in y..H {
            let v = self.y as i64 + (j * self.h / H) as i64 - at.1 as i64;
            if !tile.1 && v >= size.1 as i64 {
                break;
            }
            if !tile.1 && v < 0 {
                continue;
            }
            let sy = src.1 as i64
                + if stretch {
                    v * ih as i64 / size.1 as i64
                } else {
                    v.rem_euclid(ih as i64)
                };
            if !(0..ih as i64).contains(&sy) {
                continue;
            }
            for i in x..W {
                let u = self.x as i64 + (i * self.w / W) as i64 - at.0 as i64;
                if !tile.0 && u >= size.0 as i64 {
                    break;
                }
                if !tile.0 && u < 0 {
                    continue;
                }
                let sx = src.0 as i64
                    + if stretch {
                        u * iw as i64 / size.0 as i64
                    } else {
                        u.rem_euclid(iw as i64)
                    };
                if !(0..iw as i64).contains(&sx) {
                    continue;
                }
                if self.budget == 0 {
                    return;
                }
                self.budget -= 1;
                let k = (sy * iw as i64 + sx) as usize * 4;
                let Some(c) = img.data.get(k..k + 4) else {
                    continue;
                };
                let a = c[3] as u32;
                let d = (j * W + i) as usize * 4;
                for (dest, source) in self.pixels[d..d + 3].iter_mut().zip(c) {
                    *dest = ((a * (*source as u32) + (255 - a) * (*dest as u32)) / 255) as u8;
                }
            }
        }
    }

    fn backgrounds(&mut self, p: &Project, r: &Room, front: bool) {
        for b in r
            .backgrounds
            .iter()
            .filter(|b| b.visible && b.is_foreground == front)
        {
            if let Some(Some(bg)) = p.backgrounds.get(b.background as usize) {
                let img = &bg.image;
                let size = if b.stretch {
                    (r.width, r.height)
                } else {
                    (img.width as i32, img.height as i32)
                };
                self.image(
                    img,
                    (b.x, b.y),
                    (0, 0),
                    size,
                    (b.tile_h && !b.stretch, b.tile_v && !b.stretch),
                    b.stretch,
                );
            }
        }
    }
}
fn render(p: &Project, r: &Room) -> Vec<u8> {
    let (x, y, w, h) = match r.views.iter().find(|v| v.visible && r.views_enabled) {
        Some(v) => (v.view_x, v.view_y, v.view_w, v.view_h),
        None => (0, 0, r.width, r.height),
    };
    let [red, green, blue, _] = r.background_color.to_le_bytes();
    let mut pic = Preview {
        pixels: [red, green, blue, 255].repeat((W * H) as usize),
        x,
        y,
        w: w.clamp(1, 16384),
        h: h.clamp(1, 16384),
        budget: 5_000_000,
    };
    pic.backgrounds(p, r, false);
    let mut layers = vec![];
    for t in r.tiles.iter().take(50000) {
        if let Some(Some(b)) = p.backgrounds.get(t.background as usize) {
            layers.push((
                t.depth,
                &b.image,
                (t.x, t.y),
                (t.tile_x, t.tile_y),
                (t.width, t.height),
            ));
        }
    }
    for i in r.instances.iter().take(50000) {
        let Some(Some(o)) = p.objects.get(i.object as usize) else {
            continue;
        };
        if !o.visible {
            continue;
        }
        let Some(Some(s)) = p.sprites.get(o.sprite as usize) else {
            continue;
        };
        if let Some(f) = s.frames.first() {
            layers.push((
                o.depth,
                f,
                (
                    i.x.saturating_sub(s.origin_x),
                    i.y.saturating_sub(s.origin_y),
                ),
                (0, 0),
                (f.width as i32, f.height as i32),
            ));
        }
    }
    layers.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (_, img, at, src, size) in layers {
        pic.image(img, at, src, size, (false, false), false);
    }
    pic.backgrounds(p, r, true);
    pic.pixels
}

#[wasm_bindgen]
pub fn thumbnail(bytes: &[u8]) -> Vec<u8> {
    let Ok(p) = instance_format::read_project(bytes) else {
        return vec![];
    };
    for id in p.room_order.iter().take(6) {
        if let Some(Some(r)) = p.rooms.get(*id as usize) {
            let pixels = render(&p, r);
            if pixels
                .chunks_exact(4)
                .step_by(11)
                .filter(|v| *v != &pixels[0..4])
                .count()
                > 45
            {
                return pixels;
            }
        }
    }
    vec![]
}
