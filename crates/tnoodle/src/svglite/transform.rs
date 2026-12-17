//! `svglite.Transform`: a 2D affine matrix [a c e; b d f; 0 0 1].
use super::d2s;
use crate::java::math::{cos, sin};

const NEAR_THRESHOLD: f64 = 0.000001;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

fn is_near(a: f64, b: f64) -> bool {
    -NEAR_THRESHOLD <= a - b && a - b <= NEAR_THRESHOLD
}

impl Transform {
    pub fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Self {
        Self { a, b, c, d, e, f }
    }
    pub fn identity() -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    }
    /// `this = that * this` (Java's `concatenate`).
    pub fn concatenate(&mut self, that: &Transform) {
        let (l, r) = (*that, *self);
        let a = l.a * r.a + l.c * r.b;
        let c = l.a * r.c + l.c * r.d;
        let e = l.a * r.e + l.c * r.f + l.e;
        let b = l.b * r.a + l.d * r.b;
        let d = l.b * r.c + l.d * r.d;
        let f = l.b * r.e + l.d * r.f + l.f;
        *self = Self::new(a, b, c, d, e, f);
    }
    pub fn set_to_identity(&mut self) {
        *self = Self::identity();
    }
    pub fn is_identity(&self) -> bool {
        is_near(self.a, 1.0)
            && is_near(self.d, 1.0)
            && is_near(self.c, 0.0)
            && is_near(self.e, 0.0)
            && is_near(self.b, 0.0)
            && is_near(self.f, 0.0)
    }
    pub fn translate_instance(tx: f64, ty: f64) -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, tx, ty)
    }
    pub fn rotate_instance_about(radians: f64, anchor_x: f64, anchor_y: f64) -> Self {
        let mut t = Self::identity();
        t.translate(-anchor_x, -anchor_y);
        t.rotate(radians);
        t.translate(anchor_x, anchor_y);
        t
    }
    pub fn rotate_instance(radians: f64) -> Self {
        let (sin, cos) = (sin(radians), cos(radians));
        Self::new(cos, sin, -sin, cos, 0.0, 0.0)
    }
    pub fn rotate_about(&mut self, radians: f64, anchor_x: f64, anchor_y: f64) {
        self.concatenate(&Self::rotate_instance_about(radians, anchor_x, anchor_y));
    }
    pub fn rotate(&mut self, radians: f64) {
        self.concatenate(&Self::rotate_instance(radians));
    }
    pub fn translate(&mut self, x: f64, y: f64) {
        self.concatenate(&Self::translate_instance(x, y));
    }
    pub fn to_svg_transform(&self) -> String {
        format!(
            "matrix({},{},{},{},{},{})",
            d2s(self.a),
            d2s(self.b),
            d2s(self.c),
            d2s(self.d),
            d2s(self.e),
            d2s(self.f)
        )
    }
}
