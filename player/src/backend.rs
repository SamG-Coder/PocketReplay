//! WebGPU backend for Instance. Keep the original primitives until the next
//! full clear so synchronous GML reads can be replayed without a GPU readback.
use instance_runner::draw::{
    backend::{snap, Cull},
    soft::{line_quad, SoftBackend},
    Backend, Blend, Clip, Prim, RState, Target, Tex, Texture, Vertex,
};
use std::{
    collections::HashMap,
    rc::{Rc, Weak},
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = gmGPU)]
    fn upload(id: u32, w: u32, h: u32, pixels: &[u8]);
    #[wasm_bindgen(js_namespace = gmGPU)]
    fn release(id: u32);
    #[wasm_bindgen(js_namespace = gmGPU)]
    fn submit(w: u32, h: u32, clear: &[u8], vertices: &[f32], batches: &[u32]);
}

struct Draw {
    state: RState,
    image: Option<Tex>,
    prim: Prim,
    vertices: Vec<Vertex>,
}

#[derive(Default)]
pub struct BrowserGpu {
    cpu: SoftBackend,
    rasterized: bool,
    clear: [u8; 4],
    draws: Vec<Draw>,
    images: HashMap<u32, Weak<Texture>>,
    vertices: Vec<f32>,
    batches: Vec<u32>,
    dirty: bool,
}

// The browser owns GPUTexture objects. A Weak keeps the allocation address
// unique without keeping the pixel data alive after the game releases it.
fn texture_id(images: &mut HashMap<u32, Weak<Texture>>, image: &Rc<Texture>) -> u32 {
    if image.w == 0 || image.h == 0 {
        return 0;
    }
    let id = Rc::as_ptr(image) as u32;
    images.entry(id).or_insert_with(|| {
        upload(id, image.w, image.h, image.px.as_flattened());
        Rc::downgrade(image)
    });
    id
}

fn quad(x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) -> [Vertex; 4] {
    [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].map(|(u, v)| Vertex {
        x: x + w * u,
        y: y + h * v,
        z: 0.,
        w: 1.,
        u,
        v,
        c,
        fog: 0.,
    })
}

fn replace(clip: Clip) -> RState {
    RState::new_2d(Blend { src: 2, dst: 1 }, clip, false, false)
}

impl BrowserGpu {
    fn full(&self) -> Clip {
        let (w, h) = self.back_size();
        Clip {
            x0: 0,
            y0: 0,
            x1: w as i32,
            y1: h as i32,
        }
    }

    // Mutable surfaces and synchronous pixel reads still use the software backend.
    fn materialize(&mut self) {
        if self.rasterized {
            return;
        }
        let t = self.target();
        self.cpu.set_target(Target::Back);
        self.cpu.clear(self.full(), self.clear, true);
        for d in self.draws.drain(..) {
            self.cpu
                .draw(&d.state, d.image.as_ref(), d.prim, &d.vertices);
        }
        self.cpu.set_target(t);
        self.rasterized = true;
    }

    fn present(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let (w, h) = self.back_size();
        if w == 0 || h == 0 {
            return;
        }
        let full = self.full();
        if self.rasterized {
            self.draws.clear();
            self.draws.push(Draw {
                state: replace(full),
                image: Some(Tex::Img(Rc::new(self.cpu.read_back()))),
                prim: Prim::Quads,
                vertices: quad(0., 0., w as f32, h as f32, [1.; 4]).to_vec(),
            });
        }
        self.images.retain(|&id, weak| {
            if weak.strong_count() == 0 {
                release(id);
                false
            } else {
                true
            }
        });
        self.vertices.clear();
        self.batches.clear();
        for d in &self.draws {
            let s = &d.state;
            let c = full.intersect(s.clip);
            if c.x1 <= c.x0 || c.y1 <= c.y0 {
                continue;
            }
            let id = match &d.image {
                Some(Tex::Img(img)) => texture_id(&mut self.images, img),
                _ => 0,
            };
            // Each batch has 9 u32s: texture, flags, blend, scissor, first, count.
            let key = [
                id,
                (s.bilinear as u32) | ((s.repeat as u32) << 1),
                s.blend.src as u32
                    | ((s.blend.dst as u32) << 8)
                    | ((s.depth_test as u32) << 16)
                    | ((s.depth_write as u32) << 17)
                    | (((s.cull == Cull::KeepCw) as u32) << 18)
                    | s.mask
                        .iter()
                        .enumerate()
                        .fold(0, |m, (i, &write)| m | ((write as u32) << (19 + i))),
                c.x0 as u32,
                c.y0 as u32,
                (c.x1 - c.x0) as u32,
                (c.y1 - c.y0) as u32,
            ];
            let n = self.batches.len();
            if n == 0 || self.batches[n - 9..n - 2] != key {
                self.batches.extend(key);
                self.batches.extend([(self.vertices.len() / 15) as u32, 0]);
            }
            let first = self.vertices.len();
            let mut vertex = |v: &Vertex| {
                let p = snap(v);
                self.vertices.extend([
                    2. * p.x / w as f32 - p.w,
                    p.w - 2. * p.y / h as f32,
                    if s.depth_test || s.depth_write {
                        p.z
                    } else {
                        0.
                    },
                    p.w,
                    p.u,
                    p.v,
                ]);
                self.vertices.extend(p.c);
                self.vertices.extend(s.fog.unwrap_or_default());
                self.vertices.push(if s.fog.is_some() { p.fog } else { 0. });
                // Fully transparent sprite texels must not occlude the scenery
                // behind a depth-writing billboard.
                self.vertices
                    .push(
                        s.alpha_test
                            .unwrap_or(if s.depth_write && id != 0 { 0. } else { -1. }),
                    );
            };
            let mut emit = |q: &[Vertex]| {
                for i in [0, 1, 2, 0, 2, 3] {
                    vertex(&q[i]);
                }
            };
            match d.prim {
                Prim::Quads => d.vertices.chunks_exact(4).for_each(&mut emit),
                Prim::Triangles => d.vertices.iter().for_each(vertex),
                Prim::Lines => {
                    for l in d.vertices.chunks_exact(2) {
                        emit(&line_quad(&l[0], &l[1]));
                    }
                }
                Prim::Points => {
                    for p in &d.vertices {
                        let mut q = quad(p.x.floor(), p.y.floor(), 1., 1., p.c);
                        for a in &mut q {
                            a.u = p.u;
                            a.v = p.v;
                        }
                        emit(&q);
                    }
                }
            }
            *self.batches.last_mut().unwrap() += ((self.vertices.len() - first) / 15) as u32;
        }
        submit(w, h, &self.clear, &self.vertices, &self.batches);
    }
}

impl Backend for BrowserGpu {
    fn name(&self) -> &'static str {
        "webgpu"
    }
    fn supports_3d(&self) -> bool {
        true
    }
    fn resize_back(&mut self, w: u32, h: u32) {
        self.cpu.resize_back(w, h);
        self.clear = [0; 4];
        self.draws.clear();
        self.dirty = true;
        self.rasterized = false;
    }
    fn back_size(&self) -> (u32, u32) {
        self.cpu.back_size()
    }
    fn surface_create(&mut self, id: i32, w: u32, h: u32) {
        self.cpu.surface_create(id, w, h);
    }
    fn surface_free(&mut self, id: i32) {
        self.cpu.surface_free(id);
    }
    fn set_target(&mut self, t: Target) {
        self.cpu.set_target(t);
    }
    fn target(&self) -> Target {
        self.cpu.target()
    }
    fn clear(&mut self, clip: Clip, c: [u8; 4], depth: bool) {
        if self.target() != Target::Back {
            return self.cpu.clear(clip, c, depth);
        }
        self.dirty = true;
        if clip == self.full() && (depth || !self.rasterized) {
            self.draws.clear();
            self.rasterized = false;
            self.clear = c;
        } else if self.rasterized {
            self.cpu.clear(clip, c, depth);
        } else {
            let (w, h) = self.back_size();
            self.draw(
                &replace(clip),
                None,
                Prim::Quads,
                &quad(0., 0., w as f32, h as f32, c.map(|v| v as f32 / 255.)),
            );
        }
    }
    fn clear_depth(&mut self) {
        if self.target() != Target::Back || self.rasterized {
            self.cpu.clear_depth();
        } else if self.draws.iter().any(|d| d.state.depth_write) {
            let (w, h) = self.back_size();
            let mut s = replace(self.full());
            s.mask = [false; 4];
            s.depth_write = true;
            let mut q = quad(0., 0., w as f32, h as f32, [0.; 4]);
            for v in &mut q {
                v.z = 1.;
            }
            self.draw(&s, None, Prim::Quads, &q);
        }
    }
    fn draw(&mut self, s: &RState, tex: Option<&Tex>, p: Prim, v: &[Vertex]) {
        if self.target() != Target::Back {
            return self.cpu.draw(s, tex, p, v);
        }
        self.dirty = true;
        if self.draws.len() > 50000 {
            self.materialize();
        }
        if self.rasterized {
            return self.cpu.draw(s, tex, p, v);
        }
        let image = match tex {
            Some(Tex::Surf { id, w, h }) => Some(Tex::Img(Rc::new(self.cpu.read(
                Target::Surface(*id),
                0,
                0,
                *w,
                *h,
            )))),
            _ => tex.cloned(),
        };
        self.draws.push(Draw {
            state: *s,
            image,
            prim: p,
            vertices: v.to_vec(),
        });
    }
    fn read(&mut self, t: Target, x: i32, y: i32, w: u32, h: u32) -> Texture {
        if t == Target::Back {
            self.materialize();
        }
        self.cpu.read(t, x, y, w, h)
    }
    fn write(&mut self, t: Target, x: i32, y: i32, img: &Texture) {
        if t == Target::Back {
            self.materialize();
            self.dirty = true;
        }
        self.cpu.write(t, x, y, img);
    }
    fn flush(&mut self) {
        self.present();
    }
}
