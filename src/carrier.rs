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
        self.points.len().saturating_sub(1)
    }

    /// the sample `t` of the way along, by sample count
    pub fn sample_index(&self, t: f64) -> usize {
        (t.clamp(0.0, 1.0) * self.last() as f64) as usize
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

/// A spot where a motif can hang or stand.
pub struct Site {
    /// where its stalk leaves the strand
    pub anchor: Vec2,
    /// the unit direction the stalk leaves in
    pub toward: Vec2,
    pub stalk_pt: f64,
    /// the motif's largest radius here, as a share of the root's `site_scale_pt`
    pub share: f64,
}

#[derive(Default)]
pub struct Growth {
    pub strands: Vec<Strand>,
    pub sites: Vec<Site>,
}

/// Where a carrier grows from.
#[derive(Clone, Copy)]
pub struct Root {
    pub center: Vec2,
    /// the room the focal motif takes around `center`, zero without one
    pub radius_pt: f64,
    pub site_scale_pt: f64,
}

pub trait Carrier: Sync {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Root) -> Growth;
}

/// Spots spread evenly over a share of a strand, from `start` over `length`, each jittered by up to `jitter`.
pub struct Span {
    pub start: f64,
    pub length: f64,
    pub jitter: f64,
}

/// Motif sizes falling off from the root: the first site takes `first` of the focal motif's radius, each next `fall` of
/// the one before.
pub struct SiteShares {
    pub first: f64,
    pub fall: f64,
}

impl Span {
    /// where along a strand, from 0 to 1, the `i`th of `count` spots sits
    pub fn spot(&self, rng: &mut Rng, i: usize, count: usize) -> f64 {
        self.start + self.length * (i as f64 + 0.5) / count as f64 + rng.jitter() * self.jitter
    }
}

impl SiteShares {
    pub fn get(&self, i: usize) -> f64 {
        self.first * self.fall.powi(i as i32)
    }
}

pub fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
