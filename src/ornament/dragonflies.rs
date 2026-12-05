use std::f64::consts::FRAC_PI_2;

use super::{Bed, Layers, Ornament, figures_place, oxide_pale, strand_near};
use crate::{
    color::saturated_color,
    geometry::Vec2,
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::lens,
};

const COUNT_MAX: usize = 2;
const TRIES: usize = 60;
const REACH_PT: (f64, f64) = (14.0, 34.0);
const SPAN_PT: (f64, f64) = (11.0, 16.0);
const TILT_RAD: f64 = 0.9;
const HUE_OFFSET_NM: f64 = 140.0;
const HUE_JITTER_NM: f64 = 30.0;
const WING_SAMPLES: usize = 8;
const WING_ANGLES_RAD: [f64; 2] = [1.35, 1.75];
const SEGMENTS: usize = 8;

pub struct Dragonflies;

pub const ORNAMENT: &dyn Ornament = &Dragonflies;

impl Ornament for Dragonflies {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let strands: Vec<_> = bed.growth.strands.iter().filter(|s| s.last() > 0).collect();
        figures_place(&strands, rng, TRIES, COUNT_MAX, |rng, strand| {
            let center = strand_near(strand, rng, REACH_PT);
            let span_pt = rng.range_of(SPAN_PT);
            if !layers.claim_clear(bed.space, center, span_pt) {
                return false;
            }
            let heading = FRAC_PI_2 + rng.jitter() * TILT_RAD;
            let axis = Vec2::from_angle(heading);
            let hue_nm = bed.palette.accent_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM;
            let body = saturated_color(hue_nm).scale(0.8);
            let vein = ink(hue_nm + 40.0, 0.25);
            let membrane = oxide_pale(hue_nm + 70.0, 0.15);
            for (i, angle) in WING_ANGLES_RAD.into_iter().enumerate() {
                let length_pt = span_pt * if i == 0 { 1.0 } else { 0.9 };
                let base = center - axis * (span_pt * 0.08 * i as f64);
                for side in [-1.0, 1.0] {
                    let wing_heading = heading + side * angle;
                    let wing = lens(base, wing_heading, length_pt, 0.28, WING_SAMPLES);
                    layers.accents.polygon_add(membrane, 0.0, &wing);
                    layers.overlines.polygon_add(vein, HAIRLINE_PT * 0.4, &wing);
                    let tip = base + Vec2::from_angle(wing_heading) * (length_pt * 0.92);
                    layers.overlines.polyline_add(vein, HAIRLINE_PT * 0.3, &[base, tip]);
                    for sample in 1..WING_SAMPLES {
                        layers.overlines.polyline_add(vein, HAIRLINE_PT * 0.2, &[wing[sample], wing[wing.len() - sample]]);
                    }
                }
            }
            let tail_pt = span_pt * 1.1;
            for segment in 0..SEGMENTS {
                let t = (segment as f64 + 0.5) / SEGMENTS as f64;
                layers.accents.circle_add(body, 0.0, center - axis * (tail_pt * t), span_pt * 0.075 * (1.0 - 0.5 * t));
            }
            layers.accents.circle_add(body, 0.0, center, span_pt * 0.12);
            layers.accents.circle_add(body.scale(0.8), 0.0, center + axis * (span_pt * 0.17), span_pt * 0.1);
            true
        });
    }
}
