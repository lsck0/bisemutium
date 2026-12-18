use std::f64::consts::TAU;

use super::{HAIRLINE_PT, Motif, Trochoid, oxide_line, oxide_nm_pick};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    shape::{gcd, rose_curve, trochoid},
};

const ROSE_CHANCE: f64 = 0.3;
const INSIDE_CHANCE: f64 = 0.65;
const SAMPLES_PER_LOOP: usize = 48;
const SAMPLES_MIN: usize = 240;
const SAMPLES_MAX: usize = 4000;
const RADIUS_PER_LAYER_PT: f64 = 16.0;
const LAYERS_MAX: usize = 4;
const LAYER_SHRINK: f64 = 0.2;
const OXIDE_STEP_NM: f64 = 38.0;
const STROKE_WIDTH_PT: f64 = HAIRLINE_PT * 1.2;
const TROCHOID_PEN: (f64, f64) = (0.35, 1.5);
const ROSE_PEN: (f64, f64) = (0.0, 0.6);
const ROSE_DENOMINATOR: (usize, usize) = (1, 5);
const ROSE_NUMERATOR: (usize, usize) = (2, 8);
const FIXED_TEETH: (usize, usize) = (5, 14);
const ROLLING_TEETH_MIN: usize = 2;
const ROLLING_TRIES: usize = 8;
/// a rolling wheel that closes its curve in fewer turns than this draws too plain a figure
const LOOPS_MIN: u32 = 3;

enum Family {
    Trochoid { fixed: u32, rolling: u32, sign: f64 },
    Rose { numerator: u32, denominator: u32 },
}

impl Family {
    fn pick(rng: &mut Rng) -> Self {
        if rng.chance(ROSE_CHANCE) {
            let denominator = rng.index_of(ROSE_DENOMINATOR) as u32;
            let mut numerator = rng.index_of(ROSE_NUMERATOR) as u32;
            while gcd(numerator, denominator) != 1 {
                numerator += 1;
            }
            return Self::Rose { numerator, denominator };
        }
        let sign = if rng.chance(INSIDE_CHANCE) { 1.0 } else { -1.0 };
        let fixed = rng.index_of(FIXED_TEETH) as u32;
        let mut rolling = 1;
        for _ in 0..ROLLING_TRIES {
            let candidate = rng.index(ROLLING_TEETH_MIN, fixed as usize) as u32;
            if fixed / gcd(fixed, candidate) >= LOOPS_MIN {
                rolling = candidate;
                break;
            }
        }
        Self::Trochoid { fixed, rolling, sign }
    }

    fn samples(&self) -> usize {
        let loops = match *self {
            Self::Trochoid { fixed, rolling, .. } => (fixed + rolling) / gcd(fixed, rolling),
            Self::Rose { numerator, denominator } => numerator * denominator,
        };
        (SAMPLES_PER_LOOP * loops as usize).clamp(SAMPLES_MIN, SAMPLES_MAX)
    }

    fn trace(&self, pen: f64, samples: usize) -> Vec<Vec2> {
        match *self {
            Self::Trochoid { fixed, rolling, sign } => trochoid(fixed, rolling, sign, pen, samples),
            Self::Rose { numerator, denominator } => rose_curve(numerator, denominator, pen, samples),
        }
    }
}

impl Motif for Trochoid {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let family = Family::pick(rng);
        let samples = family.samples();
        let layers = ((radius_pt / RADIUS_PER_LAYER_PT) as usize).clamp(1, LAYERS_MAX);
        let turn_rad = rng.range(0.0, TAU);
        let oxide_nm = oxide_nm_pick(rng);
        let mut lines = Batch::default();
        for layer in 0..layers {
            let pen = match family {
                Family::Trochoid { .. } => rng.range_of(TROCHOID_PEN),
                Family::Rose { .. } => rng.range_of(ROSE_PEN),
            };
            let scale = radius_pt * (1.0 - LAYER_SHRINK * layer as f64);
            let spin_rad = turn_rad + rng.range(0.0, TAU);
            let points: Vec<Vec2> = family.trace(pen, samples).into_iter().map(|p| center + p.rotate(spin_rad) * scale).collect();
            lines.polygon_add(oxide_line(oxide_nm + OXIDE_STEP_NM * layer as f64), STROKE_WIDTH_PT, &points);
        }
        lines.stroke(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (8.0, 70.0)
    }
}
