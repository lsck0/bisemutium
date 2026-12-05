use std::f64::consts::PI;

use super::{Bed, GAP_PT, Layers, Ornament, figures_place, oxide_pale};
use crate::{
    geometry::Vec2,
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::{golden_spiral, lens},
};

const COUNT_MAX: usize = 2;
const TRIES: usize = 30;
const SLOPE_MAX: f64 = 0.6;
const HUE_OFFSET_NM: f64 = 110.0;
const HUE_JITTER_NM: f64 = 30.0;
const SHELL_PT: (f64, f64) = (4.2, 6.0);
const SHELL_TURNS: f64 = 2.5;
const CHAMBERS: usize = 9;
const BODY_LENGTH: f64 = 2.6;
const EYE_STALKS: [(f64, f64); 2] = [(0.35, 1.0), (0.85, 0.8)];

pub struct Snails;

pub const ORNAMENT: &dyn Ornament = &Snails;

impl Ornament for Snails {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let strands: Vec<_> = bed.growth.strands.iter().collect();
        figures_place(&strands, rng, TRIES, COUNT_MAX, |rng, strand| {
            if strand.last() < 4 {
                return false;
            }
            let k = rng.index(1, strand.last());
            let mut heading = strand.heading(k);
            if heading.cos() < 0.0 {
                heading -= PI;
            }
            if heading.sin().abs() > SLOPE_MAX {
                return false;
            }
            let shell_pt = rng.range_of(SHELL_PT);
            let along = Vec2::from_angle(heading);
            let up = along.perpendicular();
            let foot = strand.points[k] + up * (strand.width_pt(k) * 0.5);
            let shell = foot + up * (shell_pt * 0.95);
            if bed.space.clearance(shell) < shell_pt + GAP_PT || !layers.claim(shell, shell_pt * 1.6) {
                return false;
            }
            let hue_nm = bed.palette.accent_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM;
            let line = ink(hue_nm, 0.0);
            let tail = foot - along * (shell_pt * 1.1);
            let body = lens(tail, heading, shell_pt * BODY_LENGTH, 0.32, 5);
            let head = tail + along * (shell_pt * BODY_LENGTH * 0.92);
            layers.accents.polygon_add(oxide_pale(hue_nm + 60.0, 0.15), 0.0, &body);
            layers.overlines.polygon_add(line, HAIRLINE_PT * 0.5, &body);
            for (lean, reach) in EYE_STALKS {
                let tip = head + Vec2::from_angle(heading + lean) * (shell_pt * reach);
                layers.overlines.polyline_add(line, HAIRLINE_PT * 0.6, &[head, tip]);
                layers.accents.circle_add(line, 0.0, tip, shell_pt * 0.09);
            }
            layers.accents.circle_add(oxide_pale(hue_nm, 0.05), 0.0, shell, shell_pt);
            let spiral = golden_spiral(shell, shell_pt * 0.92, SHELL_TURNS, heading + 0.8);
            for chamber in 0..CHAMBERS {
                let at = spiral[spiral.len() - 1 - chamber * spiral.len() / (CHAMBERS * 2)];
                layers.overlines.polyline_add(line, HAIRLINE_PT * 0.35, &[shell + (at - shell) * 0.35, at]);
            }
            layers.overlines.polyline_add(line, HAIRLINE_PT * 0.7, &spiral);
            layers.overlines.circle_add(line, HAIRLINE_PT * 0.6, shell, shell_pt);
            true
        });
    }
}
