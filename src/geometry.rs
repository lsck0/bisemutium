use std::ops::{Add, Mul, Sub};

pub const SQRT3_HALF: f64 = 0.866_025_403_784_438_6;

pub fn round_to_i64(v: f64) -> i64 {
    (v + 0.5f64.copysign(v)) as i64
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Rect {
    pub x0_pt: f64,
    pub y0_pt: f64,
    pub x1_pt: f64,
    pub y1_pt: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn from_angle(angle_rad: f64) -> Self {
        Self::new(angle_rad.cos(), angle_rad.sin())
    }

    pub fn rotate(self, angle_rad: f64) -> Self {
        let (s, c) = angle_rad.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    pub fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn perpendicular(self) -> Self {
        Self::new(-self.y, self.x)
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f64> for Vec2 {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
}

impl Rect {
    pub const fn around(center: Vec2, half_pt: f64) -> Self {
        Self { x0_pt: center.x - half_pt, y0_pt: center.y - half_pt, x1_pt: center.x + half_pt, y1_pt: center.y + half_pt }
    }

    pub fn inflate(self, by_pt: f64) -> Self {
        Self { x0_pt: self.x0_pt - by_pt, y0_pt: self.y0_pt - by_pt, x1_pt: self.x1_pt + by_pt, y1_pt: self.y1_pt + by_pt }
    }

    pub const fn intersect(self, other: Self) -> Self {
        Self {
            x0_pt: self.x0_pt.max(other.x0_pt),
            y0_pt: self.y0_pt.max(other.y0_pt),
            x1_pt: self.x1_pt.min(other.x1_pt),
            y1_pt: self.y1_pt.min(other.y1_pt),
        }
    }

    pub const fn width_pt(self) -> f64 {
        self.x1_pt - self.x0_pt
    }

    pub const fn height_pt(self) -> f64 {
        self.y1_pt - self.y0_pt
    }

    pub const fn center(self) -> Vec2 {
        Vec2::new(f64::midpoint(self.x0_pt, self.x1_pt), f64::midpoint(self.y0_pt, self.y1_pt))
    }

    pub fn is_proper(self) -> bool {
        [self.x0_pt, self.y0_pt, self.x1_pt, self.y1_pt].iter().all(|v| v.is_finite()) && self.x1_pt > self.x0_pt && self.y1_pt > self.y0_pt
    }
}

/// positive for a counterclockwise polygon
pub fn signed_area(points: &[Vec2]) -> f64 {
    let count = points.len();
    (0..count).map(|i| points[i].x * points[(i + 1) % count].y - points[(i + 1) % count].x * points[i].y).sum::<f64>() * 0.5
}
