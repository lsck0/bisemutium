use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::{HAIRLINE_PT, Motif, PAPER, ink, oxide_nm_pick, tint};
use crate::{
    color::oxide_color,
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    shape::{GOLDEN_ANGLE_RAD, koch_outline, pebbles},
};

const ROOT_DROP: f64 = 0.95;
const FIT_ITERATIONS: usize = 5;
const LIMB_WIDTH_MIN_PT: f64 = 0.3;
const LEAF_BLADE_MIN_PT: f64 = 2.2;
const LEAF_OUTLINE_MIN_PT: f64 = 7.0;
const LEAF_SAMPLES: usize = 5;
const SHADE_LEVELS: f64 = 6.0;
const DETAIL_RADIUS_PT: f64 = 45.0;
const LEAF_HUE_DRIFT_NM: f64 = 14.0;
const LEAF_LIGHTEN: f64 = 0.35;
const FLORET_HUE_OFFSET_NM: f64 = 95.0;
const MOUND_HALF_WIDTH: f64 = 0.32;
const MOUND_HEIGHT: f64 = 0.09;
const MOUND_CELL_SHARE: f64 = 0.055;
const MOUND_CELL_MIN_PT: f64 = 1.4;
const LEAF_SERRATION_MIN_PT: f64 = 5.0;
const LEAF_SERRATION_DEEP_PT: f64 = 12.0;
const LEAF_SERRATION: (u32, f64) = (1, 0.5);
const LEAF_SERRATION_DEEP: (u32, f64) = (2, 0.5);
const LIMB_FADE: f64 = 0.4;
const PETAL_FADE: f64 = 0.05;
const VEIN_FADE: f64 = 0.25;
const LEAF_STROKE_DARKEN: f64 = 0.75;
const MIDRIB_WIDTH_PT: f64 = HAIRLINE_PT * 0.8;
const MIDRIB_LENGTH_SHARE: f64 = 0.8;
const FLORET_DARKEN: f64 = 0.8;
const FLORET_SHADE_BRIGHTEN: f64 = 0.15;
const FLORET_RADIUS_MIN_PT: f64 = 0.35;
const MOUND_HUE_JITTER_NM: f64 = 20.0;
const MOUND_FADE: f64 = 0.35;
const MOUND_DEPTH_FADE: f64 = 0.35;
const MOUND_RIM_FADE: f64 = 0.4;
const MOUND_RIM_WIDTH_PT: f64 = HAIRLINE_PT * 0.6;
const LEAF_WIDEST_EXPONENT: f64 = 0.7;
const PETAL_FULLNESS_EXPONENT: f64 = 0.45;

const SHRUB_DEPTH: u32 = 4;
const SHRUB_DEPTH_DETAILED: u32 = 6;
const SHRUB_LEAN_JITTER_RAD: f64 = 0.1;
const SHRUB_TRUNK_WIDTH: f64 = 0.075;
const SHRUB_LIMB_STEPS: usize = 6;
const SHRUB_BEND_JITTER_RAD: f64 = 0.05;
const SHRUB_TROPISM: f64 = 0.035;
const SHRUB_LIMB_TAPER: f64 = 0.7;
const SHRUB_LEAF_ANGLE_RAD: (f64, f64) = (0.6, 1.0);
const SHRUB_LEAF_LENGTH: f64 = 0.06;
const SHRUB_LEAF_WIDTH: f64 = 0.026;
const SHRUB_TIP_LEAF_SPREAD_RAD: f64 = 0.7;
const SHRUB_TIP_LEAF_JITTER_RAD: f64 = 0.2;
const SHRUB_TIP_LEAF_LENGTH: (f64, f64) = (0.08, 0.11);
const SHRUB_TIP_LEAF_WIDTH: f64 = 0.04;
const SHRUB_BLOSSOM_CHANCE: f64 = 0.3;
const SHRUB_BLOSSOM_RADIUS: f64 = 0.028;
const SHRUB_TRIFURCATE_CHANCE: f64 = 0.3;
const SHRUB_FORK_SPREAD_RAD: (f64, f64) = (0.32, 0.58);
const SHRUB_FORK_ASYMMETRY: f64 = 0.85;
const SHRUB_TRIFURCATE_WIDENING: f64 = 1.1;
const SHRUB_LEADER_OFFSET_RAD: f64 = 0.1;
const SHRUB_LEADER_LENGTH_SHARE: (f64, f64) = (0.75, 0.85);
const SHRUB_SIDE_LENGTH_SHARE: (f64, f64) = (0.64, 0.8);
const SHRUB_SHADE_STEP: f64 = 1.0 / 7.0;
const SHRUB_CHILD_JITTER_RAD: f64 = 0.12;
const SHRUB_CHILD_WIDTH_SHARE: f64 = 0.8;

const FROND_COUNT: (usize, usize) = (3, 6);
const FROND_DEPTH: u32 = 1;
const FROND_DEPTH_DETAILED: u32 = 2;
const FROND_FAN_RAD: f64 = 1.3;
const FROND_LEAN_JITTER_RAD: f64 = 0.1;
const FROND_CURL_RAD: (f64, f64) = (0.012, 0.026);
const FROND_LENGTH: (f64, f64) = (0.8, 1.2);
const FROND_WIDTH: f64 = 0.017;
const FROND_STEPS: usize = 12;
const FROND_STEPS_COMPOUND: usize = 18;
const FROND_TIP_WIDTH_SHARE: f64 = 0.15;
const FROND_SHADE_PER_LEVEL: f64 = 0.3;
const FROND_PINNA_SHARE: f64 = 0.32;
const FROND_PINNA_SHARE_COMPOUND: f64 = 0.27;
const FROND_PINNA_TAPER_EXPONENT: f64 = 0.8;
const FROND_PINNA_ANGLE_RAD: (f64, f64) = (0.9, 1.1);
const FROND_PINNA_WIDTH_SHARE: f64 = 0.35;
const FROND_PINNA_CURL_SHARE: f64 = 0.6;
const FROND_LEAFLET_WIDTH_SHARE: f64 = 0.42;
const FROND_TIP_LEAF_LENGTH_SHARE: f64 = 0.045;
const FROND_TIP_LEAF_WIDTH_SHARE: f64 = 0.018;

const TUFT_BLADE_COUNT: (usize, usize) = (6, 11);
const TUFT_FAN_RAD: f64 = 1.1;
const TUFT_LEAN_JITTER_RAD: f64 = 0.15;
const TUFT_BLADE_LENGTH: (f64, f64) = (0.7, 1.3);
const TUFT_BASE_SPREAD: f64 = 0.05;
const TUFT_HEADING_SHARE: f64 = 0.4;
const TUFT_BEND_SHARE: f64 = 0.03;
const TUFT_TROPISM: f64 = -0.012;
const TUFT_BLADE_STEPS: usize = 12;
const TUFT_SEED_HEAD_CHANCE: f64 = 0.4;
const TUFT_BLADE_WIDTH: f64 = 0.04;
const TUFT_BLADE_TIP_WIDTH: f64 = 0.002;
const TUFT_BLADE_TIP_WIDTH_HEADED: f64 = 0.012;
const TUFT_NOD_RAD: f64 = 0.9;
const TUFT_HEAD_LENGTH: f64 = 0.22;
const TUFT_HEAD_STEPS: usize = 10;
const TUFT_HEAD_WIDTH: (f64, f64) = (0.008, 0.004);
const TUFT_GRAIN_ANGLE_RAD: f64 = 0.28;
const TUFT_GRAIN_LENGTH: f64 = 0.045;
const TUFT_GRAIN_WIDTH: f64 = 0.02;
const TUFT_GRAIN_SHADE_STEPS: f64 = 20.0;

const FLOWER_STEM_COUNT: (usize, usize) = (1, 4);
const FLOWER_LEAN_JITTER_RAD: f64 = 0.1;
const FLOWER_FAN_RAD: f64 = 0.7;
const FLOWER_STEM_LENGTH: (f64, f64) = (0.75, 1.2);
const FLOWER_HEAD_RADIUS: (f64, f64) = (0.1, 0.16);
const FLOWER_STEM_STEPS: usize = 14;
const FLOWER_BEND_JITTER_RAD: f64 = 0.02;
const FLOWER_TROPISM: f64 = 0.03;
const FLOWER_STEM_WIDTH: (f64, f64) = (0.012, 0.008);
const FLOWER_LEAF_SPACING: usize = 3;
const FLOWER_LEAF_COUNT: usize = 3;
const FLOWER_LEAF_ANGLE_RAD: f64 = 0.8;
const FLOWER_LEAF_LENGTH: f64 = 0.18;
const FLOWER_LEAF_WIDTH: f64 = 0.055;
const FLOWER_PETAL_COUNTS: [u32; 2] = [13, 21];
const FLOWER_FLORET_COUNTS: [u32; 3] = [34, 55, 89];
const PETAL_LENGTH_SHARE: f64 = 1.15;
const PETAL_WIDTH_SHARE: f64 = 0.32;
const FLORET_DISC_SHARE: f64 = 0.62;
const FLORET_RADIUS_SHARE: f64 = 0.07;
const FLORET_CENTRE_SIZE: f64 = 0.7;
const FLORET_SIZE_GROWTH: f64 = 0.3;

struct Limb {
    points: Vec<Vec2>,
    widths: Vec<f64>,
    shade: f64,
}

#[derive(Clone, Copy)]
struct Leaf {
    base: Vec2,
    heading: f64,
    length: f64,
    width: f64,
    shade: f64,
}

impl Leaf {
    fn point_along(&self, share: f64) -> Vec2 {
        self.base + Vec2::from_angle(self.heading) * (self.length * share)
    }
}

#[derive(Clone, Copy)]
struct Sprout {
    from: Vec2,
    heading: f64,
    length: f64,
    width: f64,
}

struct Floret {
    at: Vec2,
    radius: f64,
    shade: f64,
}

fn curve(from: Vec2, heading: f64, length: f64, bend: f64, tropism: f64, steps: usize) -> Vec<(Vec2, f64)> {
    let step = length / steps as f64;
    let (mut at, mut heading) = (from, heading);
    let mut path = Vec::with_capacity(steps + 1);
    path.push((at, heading));
    for _ in 0..steps {
        heading += bend + tropism * heading.cos();
        at = at + Vec2::from_angle(heading) * step;
        path.push((at, heading));
    }
    path
}

fn fan_lean(index: usize, count: usize, fan_rad: f64) -> f64 {
    (index as f64 / (count - 1).max(1) as f64 - 0.5) * fan_rad
}

#[derive(Default)]
struct Specimen {
    limbs: Vec<Limb>,
    leaves: Vec<Leaf>,
    petals: Vec<Leaf>,
    florets: Vec<Floret>,
}

impl Specimen {
    fn limb_add(&mut self, path: &[(Vec2, f64)], width_from: f64, width_to: f64, shade: f64) {
        let last = (path.len() - 1).max(1) as f64;
        self.limbs.push(Limb {
            points: path.iter().map(|p| p.0).collect(),
            widths: (0..path.len()).map(|i| width_from + (width_to - width_from) * i as f64 / last).collect(),
            shade,
        });
    }

    fn leaf_add(&mut self, base: Vec2, heading: f64, length: f64, width: f64, shade: f64) {
        self.leaves.push(Leaf { base, heading, length, width, shade });
    }

    fn shrub(&mut self, rng: &mut Rng, sprout: Sprout, depth: u32, shade: f64) {
        let Sprout { length, width, .. } = sprout;
        let path = curve(sprout.from, sprout.heading, length, rng.jitter() * SHRUB_BEND_JITTER_RAD, SHRUB_TROPISM, SHRUB_LIMB_STEPS);
        let (end, end_heading) = path[path.len() - 1];
        let width_end = width * SHRUB_LIMB_TAPER;
        self.limb_add(&path, width, width_end, shade);
        if depth == 0 {
            for &(at, heading) in path[2..path.len() - 1].iter().step_by(2) {
                let side = rng.sign();
                let leaf_heading = heading + side * rng.range_of(SHRUB_LEAF_ANGLE_RAD);
                self.leaf_add(at, leaf_heading, SHRUB_LEAF_LENGTH, SHRUB_LEAF_WIDTH, shade);
            }
            for spread in [-SHRUB_TIP_LEAF_SPREAD_RAD, 0.0, SHRUB_TIP_LEAF_SPREAD_RAD] {
                let leaf_heading = end_heading + spread + rng.jitter() * SHRUB_TIP_LEAF_JITTER_RAD;
                let leaf_length = rng.range_of(SHRUB_TIP_LEAF_LENGTH);
                self.leaf_add(end, leaf_heading, leaf_length, SHRUB_TIP_LEAF_WIDTH, shade);
            }
            if rng.chance(SHRUB_BLOSSOM_CHANCE) {
                self.florets.push(Floret { at: end, radius: SHRUB_BLOSSOM_RADIUS, shade: rng.unit() });
            }
            return;
        }
        let children = if rng.chance(SHRUB_TRIFURCATE_CHANCE) { 3 } else { 2 };
        let spread = rng.range_of(SHRUB_FORK_SPREAD_RAD);
        for k in 0..children {
            let offset = if children == 2 {
                spread * if k == 0 { -1.0 } else { SHRUB_FORK_ASYMMETRY }
            } else {
                spread * (f64::from(k) - 1.0) * SHRUB_TRIFURCATE_WIDENING
            };
            let length_share = if offset.abs() < SHRUB_LEADER_OFFSET_RAD { SHRUB_LEADER_LENGTH_SHARE } else { SHRUB_SIDE_LENGTH_SHARE };
            let child_length = length * rng.range_of(length_share);
            let child_heading = end_heading + offset + rng.jitter() * SHRUB_CHILD_JITTER_RAD;
            let child = Sprout { from: end, heading: child_heading, length: child_length, width: width_end * SHRUB_CHILD_WIDTH_SHARE };
            self.shrub(rng, child, depth - 1, shade + SHRUB_SHADE_STEP);
        }
    }

    fn frond(&mut self, rng: &mut Rng, sprout: Sprout, curl: f64, depth: u32) {
        let Sprout { length, width, .. } = sprout;
        let steps = if depth >= 2 { FROND_STEPS_COMPOUND } else { FROND_STEPS };
        let path = curve(sprout.from, sprout.heading, length, curl, 0.0, steps);
        self.limb_add(&path, width, width * FROND_TIP_WIDTH_SHARE, f64::from(2 - depth.min(2)) * FROND_SHADE_PER_LEVEL);
        for (i, &(at, heading)) in path.iter().enumerate().skip(2) {
            let t = i as f64 / steps as f64;
            let pinna_length = length
                * if depth > 1 { FROND_PINNA_SHARE_COMPOUND } else { FROND_PINNA_SHARE }
                * (1.0 - t).powf(FROND_PINNA_TAPER_EXPONENT)
                * (0.5 + 0.5 * (PI * t).sin());
            if pinna_length <= 0.0 {
                continue;
            }
            let sides: &[f64] = if depth > 1 { &[-1.0, 1.0] } else { &[if i % 2 == 0 { 1.0 } else { -1.0 }] };
            for &side in sides {
                let angle = heading + side * rng.range_of(FROND_PINNA_ANGLE_RAD);
                if depth > 1 {
                    self.frond(
                        rng,
                        Sprout { from: at, heading: angle, length: pinna_length, width: width * FROND_PINNA_WIDTH_SHARE },
                        -side * curl.abs() * FROND_PINNA_CURL_SHARE,
                        depth - 1,
                    );
                } else {
                    self.leaf_add(at, angle, pinna_length, pinna_length * FROND_LEAFLET_WIDTH_SHARE, t);
                }
            }
        }
        let (tip, tip_heading) = path[path.len() - 1];
        self.leaf_add(tip, tip_heading, length * FROND_TIP_LEAF_LENGTH_SHARE, length * FROND_TIP_LEAF_WIDTH_SHARE, 1.0);
    }

    fn tuft(&mut self, rng: &mut Rng, blades: usize) {
        for blade in 0..blades {
            let lean = fan_lean(blade, blades, TUFT_FAN_RAD) + rng.jitter() * TUFT_LEAN_JITTER_RAD;
            let length = rng.range_of(TUFT_BLADE_LENGTH);
            let from = Vec2::new(lean * TUFT_BASE_SPREAD, 0.0);
            let path = curve(from, FRAC_PI_2 + lean * TUFT_HEADING_SHARE, length, lean * TUFT_BEND_SHARE, TUFT_TROPISM, TUFT_BLADE_STEPS);
            let headed = rng.chance(TUFT_SEED_HEAD_CHANCE);
            let tip_width = if headed { TUFT_BLADE_TIP_WIDTH_HEADED } else { TUFT_BLADE_TIP_WIDTH };
            self.limb_add(&path, TUFT_BLADE_WIDTH, tip_width, blade as f64 / blades as f64);
            if headed {
                let (top, top_heading) = path[path.len() - 1];
                let nod = top_heading - if lean.is_sign_positive() { TUFT_NOD_RAD } else { -TUFT_NOD_RAD };
                let bend = (nod - top_heading) / TUFT_HEAD_STEPS as f64;
                let head = curve(top, top_heading, TUFT_HEAD_LENGTH, bend, 0.0, TUFT_HEAD_STEPS);
                for (i, &(at, heading)) in head.iter().enumerate().skip(1) {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let shade = 0.5 + i as f64 / TUFT_GRAIN_SHADE_STEPS;
                    self.leaf_add(at, heading + side * TUFT_GRAIN_ANGLE_RAD, TUFT_GRAIN_LENGTH, TUFT_GRAIN_WIDTH, shade);
                }
                self.limb_add(&head, TUFT_HEAD_WIDTH.0, TUFT_HEAD_WIDTH.1, 1.0);
            }
        }
    }

    fn flower(&mut self, rng: &mut Rng, from: Vec2, heading: f64, length: f64, head_radius: f64) {
        let path = curve(from, heading, length, rng.jitter() * FLOWER_BEND_JITTER_RAD, FLOWER_TROPISM, FLOWER_STEM_STEPS);
        self.limb_add(&path, FLOWER_STEM_WIDTH.0, FLOWER_STEM_WIDTH.1, 0.0);
        for (k, &(at, heading)) in path.iter().enumerate().skip(FLOWER_LEAF_SPACING).step_by(FLOWER_LEAF_SPACING).take(FLOWER_LEAF_COUNT) {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let shade = k as f64 / FLOWER_STEM_STEPS as f64;
            self.leaf_add(at, heading + side * FLOWER_LEAF_ANGLE_RAD, FLOWER_LEAF_LENGTH, FLOWER_LEAF_WIDTH, shade);
        }
        let (head, head_heading) = path[path.len() - 1];
        let petals = FLOWER_PETAL_COUNTS[rng.index(0, FLOWER_PETAL_COUNTS.len())];
        for k in 0..petals {
            let heading = head_heading + TAU * f64::from(k) / f64::from(petals);
            self.petals.push(Leaf {
                base: head,
                heading,
                length: head_radius * PETAL_LENGTH_SHARE,
                width: head_radius * PETAL_WIDTH_SHARE,
                shade: 0.0,
            });
        }
        let florets = FLOWER_FLORET_COUNTS[rng.index(0, FLOWER_FLORET_COUNTS.len())];
        for k in 0..florets {
            let distance = (f64::from(k) / f64::from(florets)).sqrt();
            self.florets.push(Floret {
                at: head + Vec2::from_angle(f64::from(k) * GOLDEN_ANGLE_RAD) * (head_radius * FLORET_DISC_SHARE * distance),
                radius: head_radius * FLORET_RADIUS_SHARE * (FLORET_CENTRE_SIZE + FLORET_SIZE_GROWTH * distance),
                shade: distance,
            });
        }
    }

    fn grow(rng: &mut Rng, detailed: bool) -> Self {
        let mut plant = Self::default();
        match rng.index(0, 4) {
            0 => {
                let heading = FRAC_PI_2 + rng.jitter() * SHRUB_LEAN_JITTER_RAD;
                let trunk = Sprout { from: Vec2::new(0.0, 0.0), heading, length: 1.0, width: SHRUB_TRUNK_WIDTH };
                plant.shrub(rng, trunk, if detailed { SHRUB_DEPTH_DETAILED } else { SHRUB_DEPTH }, 0.0);
            }
            1 => {
                let fronds = rng.index(FROND_COUNT.0, FROND_COUNT.1);
                let depth = if detailed { FROND_DEPTH_DETAILED } else { FROND_DEPTH };
                for frond in 0..fronds {
                    let lean = fan_lean(frond, fronds, FROND_FAN_RAD) + rng.jitter() * FROND_LEAN_JITTER_RAD;
                    let curl = lean.signum() * rng.range_of(FROND_CURL_RAD);
                    let length = rng.range_of(FROND_LENGTH);
                    let stalk = Sprout { from: Vec2::new(0.0, 0.0), heading: FRAC_PI_2 + lean, length, width: FROND_WIDTH };
                    plant.frond(rng, stalk, curl, depth);
                }
            }
            2 => {
                let blades = rng.index(TUFT_BLADE_COUNT.0, TUFT_BLADE_COUNT.1);
                plant.tuft(rng, blades);
            }
            _ => {
                let stems = rng.index(FLOWER_STEM_COUNT.0, FLOWER_STEM_COUNT.1);
                for stem in 0..stems {
                    let lean = if stems == 1 { rng.jitter() * FLOWER_LEAN_JITTER_RAD } else { fan_lean(stem, stems, FLOWER_FAN_RAD) };
                    let length = rng.range_of(FLOWER_STEM_LENGTH);
                    let head_radius = rng.range_of(FLOWER_HEAD_RADIUS);
                    plant.flower(rng, Vec2::new(0.0, 0.0), FRAC_PI_2 + lean, length, head_radius);
                }
            }
        }
        plant
    }

    fn outline_points(&self) -> impl Iterator<Item = Vec2> + '_ {
        let limbs = self.limbs.iter().flat_map(|l| l.points.iter().copied());
        let leaves = self.leaves.iter().chain(&self.petals).map(|leaf| leaf.point_along(1.0));
        let florets = self.florets.iter().map(|f| f.at);
        limbs.chain(leaves).chain(florets)
    }
}

fn leaf_outline(leaf: &Leaf, petal: bool, to_page: impl Fn(Vec2) -> Vec2) -> Vec<Vec2> {
    let along = Vec2::from_angle(leaf.heading);
    let across = along.perpendicular();
    let half_width = |t: f64| {
        if petal {
            leaf.width * 0.5 * (PI * t).sin().max(0.0).powf(PETAL_FULLNESS_EXPONENT)
        } else {
            leaf.width * 0.5 * (PI * t.powf(LEAF_WIDEST_EXPONENT)).sin()
        }
    };
    let side = |sign: f64, t: f64| to_page(leaf.base + along * (leaf.length * t) + across * (sign * half_width(t)));
    let mut points: Vec<Vec2> = (0..=LEAF_SAMPLES).map(|k| side(1.0, k as f64 / LEAF_SAMPLES as f64)).collect();
    points.extend((1..LEAF_SAMPLES).rev().map(|k| side(-1.0, k as f64 / LEAF_SAMPLES as f64)));
    points
}

fn quantize(shade: f64) -> f64 {
    (shade.clamp(0.0, 1.0) * SHADE_LEVELS).round() / SHADE_LEVELS
}

pub struct Plant;

pub const MOTIF: &dyn Motif = &Plant;

impl Motif for Plant {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let plant = Specimen::grow(rng, radius_pt >= DETAIL_RADIUS_PT);
        let root = center - Vec2::new(0.0, radius_pt * ROOT_DROP);
        let height = plant.outline_points().map(|p| p.y).fold(0.0, f64::max).max(1e-6);
        let mut scale = 2.0 * radius_pt * ROOT_DROP / height;
        for _ in 0..FIT_ITERATIONS {
            let farthest = plant.outline_points().map(|p| (root + p * scale - center).length()).fold(0.0, f64::max);
            if farthest <= radius_pt {
                break;
            }
            scale *= radius_pt / farthest;
        }
        let to_page = |p: Vec2| root + p * scale;
        let [stem_nm, leaf_nm, flower_nm] = std::array::from_fn(|_| oxide_nm_pick(rng));
        let [mut ground, mut rim, mut limbs, mut leaves, mut veins, mut blooms] = std::array::from_fn(|_| Batch::default());
        for limb in &plant.limbs {
            let shade = quantize(limb.shade);
            let color = ink(stem_nm + shade * LEAF_HUE_DRIFT_NM, shade * LIMB_FADE);
            let count = limb.points.len();
            let mut left = Vec::with_capacity(count);
            let mut right = Vec::with_capacity(count);
            for i in 0..count {
                let (before, after) = (limb.points[i.saturating_sub(1)], limb.points[(i + 1).min(count - 1)]);
                let direction = after - before;
                let normal = direction.perpendicular() * (1.0 / direction.length().max(1e-12));
                let half_pt = (limb.widths[i] * scale).max(LIMB_WIDTH_MIN_PT) * 0.5;
                let at = to_page(limb.points[i]);
                left.push(at + normal * half_pt);
                right.push(at - normal * half_pt);
            }
            left.extend(right.into_iter().rev());
            limbs.polygon_add(color, 0.0, &left);
        }
        for (leaves_of, nm, petal) in [(&plant.leaves, leaf_nm, false), (&plant.petals, flower_nm, true)] {
            for leaf in leaves_of {
                let shade = quantize(leaf.shade);
                let length_pt = leaf.length * scale;
                let hue_nm = nm + shade * LEAF_HUE_DRIFT_NM;
                if length_pt < LEAF_BLADE_MIN_PT {
                    let stroke = oxide_color(hue_nm).scale(LEAF_STROKE_DARKEN).mix(PAPER, shade * LEAF_LIGHTEN);
                    veins.polyline_add(stroke, (leaf.width * scale).max(HAIRLINE_PT), &[to_page(leaf.base), to_page(leaf.point_along(1.0))]);
                    continue;
                }
                let mut outline = leaf_outline(leaf, petal, to_page);
                if !petal && length_pt >= LEAF_SERRATION_MIN_PT {
                    let (depth, amplitude) = if length_pt >= LEAF_SERRATION_DEEP_PT { LEAF_SERRATION_DEEP } else { LEAF_SERRATION };
                    outline = koch_outline(&outline, depth, amplitude);
                }
                leaves.polygon_add(tint(hue_nm, if petal { PETAL_FADE } else { shade * LEAF_LIGHTEN }), 0.0, &outline);
                if length_pt >= LEAF_OUTLINE_MIN_PT {
                    let line = ink(hue_nm, VEIN_FADE);
                    veins.polygon_add(line, HAIRLINE_PT, &outline);
                    veins.polyline_add(line, MIDRIB_WIDTH_PT, &[to_page(leaf.base), to_page(leaf.point_along(MIDRIB_LENGTH_SHARE))]);
                }
            }
        }
        for floret in &plant.florets {
            let shade = quantize(floret.shade);
            let color =
                oxide_color(flower_nm + FLORET_HUE_OFFSET_NM + shade * LEAF_HUE_DRIFT_NM).scale(FLORET_DARKEN + FLORET_SHADE_BRIGHTEN * shade);
            blooms.circle_add(color, 0.0, to_page(floret.at), (floret.radius * scale).max(FLORET_RADIUS_MIN_PT));
        }
        let cell_pt = (radius_pt * MOUND_CELL_SHARE).max(MOUND_CELL_MIN_PT);
        for (pebble, depth) in pebbles(rng, root, MOUND_HALF_WIDTH * radius_pt, MOUND_HEIGHT * radius_pt, cell_pt) {
            let hue_nm = stem_nm + rng.jitter() * MOUND_HUE_JITTER_NM;
            ground.polygon_add(tint(hue_nm, MOUND_FADE + MOUND_DEPTH_FADE * depth), 0.0, &pebble);
            rim.polygon_add(ink(hue_nm, MOUND_RIM_FADE), MOUND_RIM_WIDTH_PT, &pebble);
        }
        ground.fill(painter);
        rim.stroke(painter);
        limbs.fill(painter);
        leaves.fill(painter);
        veins.stroke(painter);
        blooms.fill(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (20.0, 95.0)
    }

    fn standing_height(&self) -> Option<f64> {
        Some(ROOT_DROP)
    }
}
