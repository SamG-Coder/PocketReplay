//! Browser subset of GMPhysics. Box contacts use projected extents of
//! rotated shapes. Circles and polygons use their enclosing boxes. There
//! is no native plugin, general joint solver or collision callback here.
#[derive(Default)]
pub struct World {
    bodies: Vec<Option<Body>>,
    poly: Vec<Vec<[f64; 2]>>,
    gravity: [f64; 2],
    friction: f64,
    bounce: f64,
    paused: bool,
}
struct Body {
    p: [f64; 2],
    v: [f64; 2],
    radius: [f64; 2],
    angle: f64,
    spin: f64,
    mass: f64,
    enabled: bool,
}
impl Body {
    fn extent(&self) -> [f64; 2] {
        let [x, y] = self.radius;
        let (s, c) = self.angle.to_radians().sin_cos();
        [c.abs() * x + s.abs() * y, s.abs() * x + c.abs() * y]
    }
    fn inv(&self) -> f64 {
        if self.mass <= 0. {
            0.
        } else {
            1. / self.mass
        }
    }
}
impl World {
    fn step(&mut self, dt: f64) {
        if self.paused || dt <= 0. {
            return;
        }
        let n = (dt * 100.).ceil().clamp(1., 8.) as usize;
        let h = dt.min(0.08) / n as f64;
        let mut live: Vec<_> = self
            .bodies
            .iter_mut()
            .flatten()
            .filter(|b| b.enabled)
            .collect();
        for _ in 0..n {
            for b in &mut live {
                if b.mass <= 0. {
                    continue;
                }
                for i in 0..2 {
                    b.v[i] = (b.v[i] + self.gravity[i] * h * 10.).clamp(-2000., 2000.);
                    b.p[i] += b.v[i] * h * 10.;
                }
                b.angle += b.spin * h * 10.;
            }
            let r: Vec<_> = live.iter().map(|b| b.extent()).collect();
            for _ in 0..3 {
                for j in 1..live.len() {
                    let (others, rest) = live.split_at_mut(j);
                    let b = &mut rest[0];
                    for (i, a) in others.iter_mut().enumerate() {
                        let (wa, wb) = (a.inv(), b.inv());
                        let w = wa + wb;
                        if w == 0. {
                            continue;
                        }
                        let dx = r[i][0] + r[j][0] - (a.p[0] - b.p[0]).abs();
                        if dx <= 0. {
                            continue;
                        }
                        let dy = r[i][1] + r[j][1] - (a.p[1] - b.p[1]).abs();
                        if dy <= 0. {
                            continue;
                        }
                        let axis = usize::from(dy < dx);
                        let dir = (a.p[axis] - b.p[axis]).signum();
                        let sep = dx.min(dy) * dir / w;
                        a.p[axis] += sep * wa;
                        b.p[axis] -= sep * wb;
                        let closing = (b.v[axis] - a.v[axis]) * dir;
                        if closing <= 0. {
                            continue;
                        }
                        let impulse =
                            closing * (if closing < 4. { 1. } else { 1. + self.bounce }) / w;
                        a.v[axis] += dir * impulse * wa;
                        b.v[axis] -= dir * impulse * wb;
                        let t = 1 - axis;
                        let limit = self.friction * impulse;
                        let drag = ((b.v[t] - a.v[t]) / w).clamp(-limit, limit);
                        a.v[t] += drag * wa;
                        b.v[t] -= drag * wb;
                        a.spin *= 0.92;
                        b.spin *= 0.92;
                    }
                }
            }
        }
    }
    pub fn dispatch(&mut self, op: &str, a: [f64; 7]) -> Result<f64, &'static str> {
        if !a.iter().all(|v| v.is_finite() && v.abs() <= 1e8) {
            return Err("Invalid rigid body value");
        }
        let idx = a[0] as usize;
        match op {
            "init_physics" => *self = Self::default(),
            "clear_bodies" => {
                self.bodies.clear();
                self.poly.clear()
            }
            "set_gravity" => self.gravity = [a[0], a[1]],
            "set_pause" => self.paused = a[0] != 0.,
            "set_friction" => self.friction = a[0].clamp(0., 2.),
            "set_restitution" => self.bounce = a[0].clamp(0., 1.),
            "update_bodies" => self.step(a[0]),
            "create_polygon" => {
                if self.poly.len() >= 8192 {
                    return Err("Too many polygons");
                }
                self.poly.push(Vec::new());
                return Ok((self.poly.len() - 1) as f64);
            }
            "add_vertex" => {
                let p = self.poly.get_mut(idx).ok_or("Unknown polygon")?;
                if p.len() >= 128 {
                    return Err("Too many polygon vertices");
                }
                p.push([a[1], a[2]]);
            }
            "create_body" => {
                let size = match a[3] as i32 {
                    100 | 103 => [a[4], a[5]],
                    101 => [2. * a[4]; 2],
                    104 => {
                        let pts = self.poly.get(a[4] as usize).ok_or("Missing body polygon")?;
                        [0, 1].map(|i| {
                            pts.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max)
                                - pts.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min)
                        })
                    }
                    _ => return Err("Unsupported GMPhysics shape"),
                };
                let r = size.map(|v| (v * 0.5).clamp(0.1, 1e5));
                let body = Body {
                    p: [a[0], a[1]],
                    v: [0.; 2],
                    angle: 0.,
                    spin: 0.,
                    enabled: true,
                    radius: r,
                    mass: if a[2] <= 0. {
                        0.
                    } else {
                        (a[2] * r[0] * r[1] / 25.).clamp(0.001, 1e8)
                    },
                };
                if self.bodies.len() >= 32768 || self.bodies.iter().flatten().count() >= 512 {
                    return Err("Too many active bodies");
                }
                self.bodies.push(Some(body));
                return Ok((self.bodies.len() - 1) as f64);
            }
            "destroy_body" => {
                if let Some(b) = self.bodies.get_mut(idx) {
                    *b = None
                }
            }
            _ => {
                let Some(b) = self.bodies.get_mut(idx).and_then(Option::as_mut) else {
                    return Ok(0.);
                };
                match op {
                    "get_body_x" => return Ok(b.p[0]),
                    "get_body_y" => return Ok(b.p[1]),
                    "get_body_rotation" => return Ok(b.angle),
                    "get_body_rotspeed" => return Ok(b.spin),
                    "get_body_hspeed" => return Ok(b.v[0]),
                    "get_body_vspeed" => return Ok(b.v[1]),
                    "get_body_mass" => return Ok(b.mass),
                    "get_body_enabled" => return Ok(b.enabled as u8 as f64),
                    "set_body_position" => b.p = [a[1], a[2]],
                    "set_body_rotation" => b.angle = a[1],
                    "set_body_rotspeed" => b.spin = a[1],
                    "set_body_mass" => b.mass = a[1].max(0.001),
                    "set_body_hspeed" => b.v[0] = a[1],
                    "set_body_vspeed" => b.v[1] = a[1],
                    "set_body_enabled" => b.enabled = a[1] != 0.,
                    "add_force" | "add_force_position" => {
                        if b.mass > 0. {
                            for j in 0..2 {
                                b.v[j] += a[j + 1] / b.mass;
                            }
                        }
                    }
                    _ => return Err("Unsupported GMPhysics operation"),
                }
            }
        }
        Ok(1.)
    }
}
#[test]
fn stack_on_static_floor() {
    let mut w = World::default();
    let mut call = |name: &str, values: &[f64]| {
        let mut a = [0.; 7];
        a[..values.len()].copy_from_slice(values);
        w.dispatch(name, a).unwrap()
    };
    call("set_gravity", &[0., 5.]);
    call("create_body", &[0., 200., 0., 100., 300., 20.]);
    for y in [100., 20.] {
        call("create_body", &[0., y, 1., 100., 40., 40.]);
    }
    for _ in 0..150 {
        call("update_bodies", &[1. / 60.]);
    }
    assert!((call("get_body_y", &[2.]) - 130.).abs() < 0.1);
    call("destroy_body", &[1.]);
    for _ in 0..90 {
        call("update_bodies", &[1. / 60.]);
    }
    assert!((call("get_body_y", &[2.]) - 170.).abs() < 0.1);
}
