use std::f64::consts::TAU;

use crate::{
    carrier::{Growth, Site, Strand},
    color::{Rgb, saturated_color},
    geometry::{Rect, Vec2},
    motif::{HAIRLINE_PT, PAPER, ink, tint},
    pdf::{Batch, Painter},
    recipe::Palette,
    rng::Rng,
    shape::{koch_outline, lens},
    space::Space,
};

include!(concat!(env!("OUT_DIR"), "/ornament.rs"));

pub const GAP_PT: f64 = 1.5;
const LEAF_WIDTH: f64 = 0.36;
const LEAF_HUE_SHIFT_NM: f64 = 14.0;
const LEAF_VEIN_MIN_PT: f64 = 6.0;
const LEAF_VEIN_PAIRS: u32 = 3;
const LEAF_VEIN_ANGLE_RAD: f64 = 0.7;
const SPROUT_STRAND_MIN_PT: f64 = 8.0;
const CURL_SAMPLES: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Banner,
    Divider,
    Sprig,
    Meadow,
}

pub struct Bed<'a> {
    pub place: Place,
    pub space: &'a Space,
    pub region: Rect,
    pub growth: &'a Growth,
    pub crowns: &'a [Site],
    pub root: Vec2,
    pub root_radius_pt: f64,
    pub palette: &'a Palette,
}

#[derive(Default)]
pub struct Layers {
    pub wood: Batch,
    pub foliage: Batch,
    pub lines: Batch,
    pub accents: Batch,
    pub overlines: Batch,
    claims: Vec<(Vec2, f64)>,
}

pub struct Sprout {
    pub base: Vec2,
    pub heading: f64,
    pub length_pt: f64,
    pub shade: f64,
}

pub trait Ornament: Sync {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers);

    fn grows_in(&self, place: Place) -> bool {
        place != Place::Sprig
    }
}

pub fn all_free<'a>(space: &Space, points: impl IntoIterator<Item = &'a Vec2>) -> bool {
    points.into_iter().all(|&p| space.is_free(p))
}

pub fn strand_vigor_scale(strand: &Strand) -> f64 {
    0.5 + 0.5 * strand.vigor
}

pub fn strand_near(strand: &Strand, rng: &mut Rng, reach_pt: (f64, f64)) -> Vec2 {
    let near = strand.points[rng.index(0, strand.last() + 1)];
    near + Vec2::from_angle(rng.range(0.0, TAU)) * rng.range_of(reach_pt)
}

pub fn leaf_hue_nm(palette: &Palette, shade: f64) -> f64 {
    palette.leaf_nm + shade * LEAF_HUE_SHIFT_NM
}

pub fn oxide_pale(hue_nm: f64, pale: f64) -> Rgb {
    saturated_color(hue_nm).mix(PAPER, pale)
}

pub fn ribbon(points: &[Vec2], widths: &[f64]) -> Vec<Vec2> {
    let count = points.len();
    let mut left = Vec::with_capacity(2 * count);
    let mut right = Vec::with_capacity(count);
    for i in 0..count {
        let direction = points[(i + 1).min(count - 1)] - points[i.saturating_sub(1)];
        let normal = direction.perpendicular() * (0.5 * widths[i] / direction.length().max(1e-12));
        left.push(points[i] + normal);
        right.push(points[i] - normal);
    }
    left.extend(right.into_iter().rev());
    left
}

pub fn curl(from: Vec2, heading: f64, turn: f64, radius_pt: f64, turns: f64) -> Vec<Vec2> {
    let mut at = from;
    let mut points = vec![at];
    for step in 1..=CURL_SAMPLES {
        let t = step as f64 / CURL_SAMPLES as f64;
        let step_pt = radius_pt * TAU * turns / CURL_SAMPLES as f64 * (1.0 - 0.7 * t);
        at = at + Vec2::from_angle(heading + turn * TAU * turns * t * t) * step_pt;
        points.push(at);
    }
    points
}

impl Layers {
    pub fn paint(mut self, painter: &mut Painter) {
        self.wood.fill(painter);
        self.foliage.fill(painter);
        self.lines.stroke(painter);
        self.accents.fill(painter);
        self.overlines.stroke(painter);
    }

    pub fn is_available(&self, center: Vec2, radius_pt: f64) -> bool {
        !self.claims.iter().any(|&(claimed, r)| (claimed - center).length() < r + radius_pt - 0.3 * r.min(radius_pt))
    }

    pub fn claim(&mut self, center: Vec2, radius_pt: f64) -> bool {
        let available = self.is_available(center, radius_pt);
        if available {
            self.claims.push((center, radius_pt));
        }
        available
    }

    pub fn claim_free<'a>(&mut self, space: &Space, points: impl IntoIterator<Item = &'a Vec2>, center: Vec2, radius_pt: f64) -> bool {
        all_free(space, points) && self.claim(center, radius_pt)
    }

    pub fn claim_clear(&mut self, space: &Space, center: Vec2, radius_pt: f64) -> bool {
        space.clearance(center) >= radius_pt + GAP_PT && self.claim(center, radius_pt + GAP_PT)
    }

    pub fn leaf_add(&mut self, palette: &Palette, base: Vec2, heading: f64, length_pt: f64, shade: f64) {
        let (depth, amplitude) = if length_pt >= 10.0 { (2, 0.55) } else { (1, 1.0) };
        let blade = koch_outline(&lens(base, heading, length_pt, LEAF_WIDTH, 3), depth, amplitude);
        let hue_nm = leaf_hue_nm(palette, shade);
        self.foliage.polygon_add(tint(hue_nm, shade * 0.05), 0.0, &blade);
        self.lines.polygon_add(ink(palette.leaf_nm, 0.15), HAIRLINE_PT * 0.7, &blade);
        let vein = tint(hue_nm, 0.45);
        let along = Vec2::from_angle(heading);
        self.lines.polyline_add(vein, HAIRLINE_PT * 0.6, &[base, base + along * (length_pt * 0.85)]);
        if length_pt < LEAF_VEIN_MIN_PT {
            return;
        }
        for pair in 1..=LEAF_VEIN_PAIRS {
            let t = f64::from(pair) / f64::from(LEAF_VEIN_PAIRS + 1);
            let from = base + along * (length_pt * t);
            let reach_pt = length_pt * LEAF_WIDTH * 0.5 * (1.0 - (2.0 * t - 1.0).powi(2)) * 0.8;
            for side in [-1.0, 1.0] {
                let to = from + Vec2::from_angle(heading + side * LEAF_VEIN_ANGLE_RAD) * reach_pt;
                self.lines.polyline_add(vein, HAIRLINE_PT * 0.45, &[from, to]);
            }
        }
    }
}

impl Sprout {
    pub fn along(&self, share: f64) -> Vec2 {
        self.base + Vec2::from_angle(self.heading) * (self.length_pt * share)
    }
}

pub fn sprouts(bed: &Bed, rng: &mut Rng, every_pt: f64, length_pt: (f64, f64), angle: (f64, f64)) -> Vec<Sprout> {
    let mut sprouts = Vec::new();
    for strand in bed.growth.strands.iter().filter(|s| s.length_pt() >= SPROUT_STRAND_MIN_PT) {
        let scale = strand_vigor_scale(strand);
        let mut walked_pt = 0.0;
        let mut next_pt = every_pt * scale * rng.range(0.5, 1.0);
        let mut side = rng.sign();
        for k in 1..=strand.last() {
            walked_pt += (strand.points[k] - strand.points[k - 1]).length();
            if walked_pt < next_pt || !bed.space.is_free(strand.points[k]) {
                continue;
            }
            next_pt += every_pt * scale * rng.range(0.7, 1.3);
            side = -side;
            let shade = k as f64 / strand.last() as f64;
            sprouts.push(Sprout {
                base: strand.points[k],
                heading: strand.heading(k) + side * rng.range_of(angle),
                length_pt: rng.range_of(length_pt) * scale * (1.0 - 0.4 * shade),
                shade,
            });
        }
    }
    sprouts
}

pub fn figures_place(strands: &[&Strand], rng: &mut Rng, tries: usize, count_max: usize, mut place: impl FnMut(&mut Rng, &Strand) -> bool) {
    if strands.is_empty() {
        return;
    }
    let mut count = 0;
    for _ in 0..tries {
        if count == count_max {
            break;
        }
        let strand = strands[rng.index(0, strands.len())];
        if place(rng, strand) {
            count += 1;
        }
    }
}
