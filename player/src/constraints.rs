//! Browser approximation of a legacy chain and line collision interface.
//! The game supplies the initial particle locations, obstacles and boosts.
//! Distances are pixels. The clock is the game's step event.
use std::ops::{Add, Mul, Sub};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct V(f64, f64);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f64> for V {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        V(self.0 * k, self.1 * k)
    }
}
impl V {
    fn dot(self, b: V) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
    fn unit(self) -> V {
        self * (1. / self.norm().max(1e-7))
    }
}

#[derive(Clone, Copy, Default)]
struct Node {
    pos: V,
    start: Option<V>,
    prev: V,
}

#[derive(Clone, Copy, PartialEq)]
struct Segment {
    a: V,
    b: V,
    layer: i32,
}

#[derive(Default)]
pub struct Constraints {
    nodes: Vec<Node>,
    segments: Vec<Segment>,
    boosts: Vec<V>,
    length: f64,
    radius: f64,
    speed: f64,
    contact: bool,
}
impl Constraints {
    pub fn dispatch(&mut self, op: &str, a: [f64; 5]) -> Result<f64, &'static str> {
        if !a.iter().all(|v| v.is_finite() && v.abs() <= 1e8) {
            return Err("Invalid physics coordinate");
        }
        let at = V(a[0], a[1]);
        match op {
            "init" => {
                if !(1..=32).contains(&(a[0] as usize)) || a[1] < 1. || a[2] < 1. {
                    return Err("Invalid constraint dimensions");
                }
                *self = Self {
                    nodes: vec![Node::default(); a[0] as usize],
                    length: a[1],
                    radius: a[2],
                    ..Default::default()
                };
            }
            "reset" => {
                self.contact = false;
                self.speed = 0.;
                for n in &mut self.nodes {
                    if let Some(start) = n.start {
                        n.pos = start;
                        n.prev = start;
                    }
                }
            }
            "get_x" | "get_y" => {
                let n = self
                    .nodes
                    .get_mut(a[0] as usize)
                    .ok_or("Invalid particle index")?;
                if n.start.is_none() {
                    n.pos = V(a[1], a[2]);
                    n.start = Some(n.pos);
                    n.prev = n.pos;
                }
                return Ok(if op == "get_x" { n.pos.0 } else { n.pos.1 });
            }
            "create_line" | "create_point" | "delete_line" | "delete_point" => {
                let (b, layer) = if op.ends_with("_point") {
                    (at, a[2])
                } else {
                    (V(a[2], a[3]), a[4])
                };
                let s = Segment {
                    a: at,
                    b,
                    layer: layer as i32,
                };
                if op.starts_with("delete") {
                    if let Some(i) = self
                        .segments
                        .iter()
                        .position(|v| *v == s || *v == Segment { a: b, b: at, ..s })
                    {
                        self.segments.swap_remove(i);
                    }
                } else if self.segments.len() < 32768 {
                    self.segments.push(s)
                } else {
                    return Err("Too many line colliders");
                }
            }
            "create_accel" => {
                if self.boosts.len() < 4096 {
                    self.boosts.push(at)
                } else {
                    return Err("Too many accelerators");
                }
            }
            "delete_accel" => self.boosts.retain(|p| *p != at),
            "col_clear" => {
                self.segments.clear();
                self.boosts.clear();
            }
            "step" => return Ok(self.step()),
            "get_speed" => return Ok(self.speed),
            _ => return Err("Unsupported physics request"),
        }
        Ok(0.)
    }
    fn step(&mut self) -> f64 {
        if self.nodes.is_empty() || self.nodes.iter().any(|p| p.start.is_none()) {
            return 0.;
        }
        let old = self.nodes[0].pos;
        let mut touch = false;
        let mut impact = false;
        // Verlet integration with substeps to avoid skipping thin rails.
        let steps = (self.speed / (self.radius * 0.45)).ceil().clamp(1., 8.);
        let dt = 1. / steps;
        for _ in 0..steps as usize {
            for n in &mut self.nodes {
                let mut v = (n.pos - n.prev) * (1. - 0.001 * dt);
                if self
                    .boosts
                    .iter()
                    .any(|p| (n.pos - *p).norm() < self.radius + 32.)
                {
                    v = v + if v.norm() > 0.1 { v.unit() } else { V(1., 0.) } * (0.85 * dt);
                }
                if v.norm() > 64. {
                    v = v.unit() * 64.
                }
                n.prev = n.pos;
                n.pos = n.pos + (v + V(0., 0.245 * dt)) * dt;
            }
            for _ in 0..6 {
                for i in 1..self.nodes.len() {
                    let d = self.nodes[i].pos - self.nodes[i - 1].pos;
                    let adjust = d.unit() * ((d.norm() - self.length) * 0.5);
                    self.nodes[i].pos = self.nodes[i].pos - adjust;
                    self.nodes[i - 1].pos = self.nodes[i - 1].pos + adjust;
                }
                for n in &mut self.nodes {
                    for s in &self.segments {
                        let r = self.radius;
                        if n.pos.0 < s.a.0.min(s.b.0) - r
                            || n.pos.0 > s.a.0.max(s.b.0) + r
                            || n.pos.1 < s.a.1.min(s.b.1) - r
                            || n.pos.1 > s.a.1.max(s.b.1) + r
                        {
                            continue;
                        }
                        let d = s.b - s.a;
                        let t = ((n.pos - s.a).dot(d) / d.dot(d).max(1e-8)).clamp(0., 1.);
                        let q = s.a + d * t;
                        let diff = n.pos - q;
                        if diff.dot(diff) >= r * r {
                            continue;
                        }
                        let normal = if diff.norm() > 1e-7 {
                            diff.unit()
                        } else {
                            V(0., -1.)
                        };
                        impact |= (n.pos - n.prev).dot(normal) < -2. * dt;
                        n.pos = q + normal * r;
                        touch = true;
                    }
                }
            }
            for n in &mut self.nodes {
                n.prev = n.pos - (n.pos - n.prev) * steps;
            }
        }
        self.speed = (self.nodes[0].pos - old).norm();
        let state = if touch && !self.contact { 3. } else { 0. };
        self.contact = touch;
        state + if impact { 2. } else { 0. }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fall_onto_rail_then_remove_and_reset() {
        let mut s = Constraints::default();
        s.dispatch("init", [2., 30., 8., 0., 0.]).unwrap();
        for i in 0..2 {
            s.dispatch("get_x", [i as f64, 50. - 30. * i as f64, 20., 0., 0.])
                .unwrap();
        }
        let floor = [0., 100., 90., 100., 0.];
        s.dispatch("create_line", floor).unwrap();
        for _ in 0..150 {
            s.step();
        }
        assert!((s.nodes[0].pos.1 - 92.).abs() < 0.01);
        assert!((s.nodes[1].pos.0 - 20.).abs() < 0.01);
        s.dispatch("delete_line", floor).unwrap();
        for _ in 0..30 {
            s.step();
        }
        assert!(s.nodes[0].pos.1 > 105.);
        s.dispatch("reset", [0.; 5]).unwrap();
        assert_eq!(s.nodes[0].pos, V(50., 20.));
        assert!(s.dispatch("get_x", [5.; 5]).is_err());
    }
}
