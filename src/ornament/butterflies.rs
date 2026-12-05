use std::f64::consts::FRAC_PI_2;

use super::{Bed, Layers, Ornament, Place, curl, figures_place, oxide_pale, strand_near};
use crate::{
    color::saturated_color,
    geometry::Vec2,
    motif::{HAIRLINE_PT, PAPER, ink},
    rng::Rng,
    shape::butterfly,
};

const COUNT_MAX: usize = 3;
const MEADOW_SPACING_PT: f64 = 90.0;
const MEADOW_SCALE: f64 = 1.35;
const TRIES: usize = 80;
const REACH_PT: (f64, f64) = (9.0, 26.0);
const RADIUS_PT: (f64, f64) = (7.0, 11.0);
const TILT_RAD: f64 = 0.45;
const HUE_OFFSET_NM: f64 = 70.0;
const HUE_JITTER_NM: f64 = 25.0;
const VEINS_MIN_PT: f64 = 8.0;

pub struct Butterflies;

pub const ORNAMENT: &dyn Ornament = &Butterflies;

impl Ornament for Butterflies {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let strands: Vec<_> = bed.growth.strands.iter().filter(|s| s.last() > 0).collect();
        let (count_max, scale) = if bed.place == Place::Meadow {
            (((bed.region.x1_pt - bed.region.x0_pt) / MEADOW_SPACING_PT) as usize, MEADOW_SCALE)
        } else {
            (COUNT_MAX, 1.0)
        };
        figures_place(&strands, rng, TRIES, count_max, |rng, strand| {
            let center = strand_near(strand, rng, REACH_PT);
            let radius_pt = rng.range_of(RADIUS_PT) * scale;
            if !layers.claim_clear(bed.space, center, radius_pt) {
                return false;
            }
            let heading = FRAC_PI_2 + rng.jitter() * TILT_RAD;
            let axis = Vec2::from_angle(heading);
            let hue_nm = bed.palette.accent_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM;
            let (wings, veins) = butterfly(center, radius_pt, heading);
            layers.accents.polygon_add(oxide_pale(hue_nm, 0.05), 0.0, &wings);
            let accent = saturated_color(hue_nm + 40.0).scale(0.55);
            layers.overlines.polygon_add(accent, HAIRLINE_PT * 0.5, &wings);
            if radius_pt >= VEINS_MIN_PT {
                layers.overlines.polyline_add(accent, HAIRLINE_PT * 0.25, &veins);
            } else {
                for side in [-1.0, 1.0] {
                    let spot = center + axis.perpendicular() * (side * radius_pt * 0.45) + axis * (radius_pt * 0.2);
                    layers.accents.circle_add(saturated_color(hue_nm + 90.0), 0.0, spot, radius_pt * 0.13);
                    layers.accents.circle_add(PAPER, 0.0, spot, radius_pt * 0.13 * 0.4);
                }
            }
            let body = ink(hue_nm, 0.0);
            let tail = center - axis * (radius_pt * 0.3);
            let head = center + axis * (radius_pt * 0.35);
            layers.overlines.polyline_add(body, 0.7, &[tail, head]);
            for side in [-1.0, 1.0] {
                let antenna = curl(head, heading - side * 0.35, side, radius_pt * 0.12, 0.6);
                layers.overlines.polyline_add(body, HAIRLINE_PT * 0.8, &antenna);
            }
            true
        });
    }
}
