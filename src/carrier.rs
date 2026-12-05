use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
};

include!(concat!(env!("OUT_DIR"), "/carrier.rs"));

const TAPER_POWER: f64 = 0.8;

pub struct Strand {
    pub points: Vec<Vec2>,
    pub width_root_pt: f64,
    pub width_tip_pt: f64,
    pub vigor: f64,
}

impl Strand {
    pub const fn last(&self) -> usize {
        self.points.len() - 1
    }

    pub fn heading(&self, k: usize) -> f64 {
        let delta = self.points[(k + 1).min(self.last())] - self.points[k.saturating_sub(1)];
        delta.y.atan2(delta.x)
    }

    pub fn normal(&self, k: usize) -> Vec2 {
        Vec2::from_angle(self.heading(k)).perpendicular()
    }

    pub fn width_pt(&self, k: usize) -> f64 {
        let t = k as f64 / self.last().max(1) as f64;
        self.width_tip_pt + (self.width_root_pt - self.width_tip_pt) * (1.0 - t).powf(TAPER_POWER)
    }

    pub fn length_pt(&self) -> f64 {
        self.points.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    pub fn tip_site(&self, stalk_pt: f64, share: f64) -> Site {
        let tip = self.last();
        Site { anchor: self.points[tip], toward: Vec2::from_angle(self.heading(tip)), stalk_pt, share }
    }
}

pub struct Site {
    pub anchor: Vec2,
    pub toward: Vec2,
    pub stalk_pt: f64,
    pub share: f64,
}

#[derive(Default)]
pub struct Growth {
    pub strands: Vec<Strand>,
    pub sites: Vec<Site>,
}

pub trait Carrier: Sync {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Vec2, root_radius_pt: f64) -> Growth;
}

pub fn sample_index(strand: &Strand, t: f64) -> usize {
    (t.clamp(0.0, 1.0) * strand.last() as f64) as usize
}

pub fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
