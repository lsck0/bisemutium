use std::f64::consts::FRAC_PI_2;

use super::{Bed, Layers, Ornament, Place};
use crate::{
    geometry::Vec2,
    motif::{HAIRLINE_PT, PAPER, tint},
    rng::Rng,
};

const DROP_PT: f64 = 5.0;
const END_MARGIN_PT: f64 = 12.0;
const TICK_PT: f64 = 2.2;
const FIBONACCI: [f64; 12] = [1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0, 34.0, 55.0, 89.0, 144.0, 233.0];
const DIAMOND_PT: f64 = 1.6;
const DIAMOND_EVERY: usize = 3;
const STEP_PT: f64 = 1.0;

pub struct Rule;

pub const ORNAMENT: &dyn Ornament = &Rule;

impl Ornament for Rule {
    fn grows_in(&self, place: Place) -> bool {
        place == Place::Banner
    }

    fn grow(&self, bed: &Bed, _rng: &mut Rng, layers: &mut Layers) {
        let y = bed.region.y1_pt - DROP_PT;
        let x_start = bed.root.x + bed.root_radius_pt;
        let x_end = bed.region.x1_pt - END_MARGIN_PT;
        if x_end - x_start < 4.0 * TICK_PT {
            return;
        }
        let free = |x: f64| bed.space.is_free(Vec2::new(x, y));
        let color = bed.palette.stem.mix(PAPER, 0.3);
        let width_pt = HAIRLINE_PT * 0.7;
        let mut x = x_start;
        while x < x_end {
            if free(x) {
                let run_start = x;
                while x < x_end && free(x) {
                    x += STEP_PT;
                }
                layers.lines.polyline_add(color, width_pt, &[Vec2::new(run_start, y), Vec2::new(x, y)]);
            }
            x += STEP_PT;
        }
        let scale = FIBONACCI[FIBONACCI.len() - 1].ln();
        for (i, value) in FIBONACCI.iter().enumerate() {
            let tick_x = x_start + (x_end - x_start) * value.ln() / scale;
            if !free(tick_x) {
                continue;
            }
            if i % DIAMOND_EVERY == DIAMOND_EVERY - 1 {
                let at = Vec2::new(tick_x, y);
                let diamond: Vec<Vec2> = (0..4).map(|k| at + Vec2::from_angle(FRAC_PI_2 * f64::from(k)) * DIAMOND_PT).collect();
                layers.accents.polygon_add(tint(bed.palette.accent_nm, 0.2), 0.0, &diamond);
                layers.lines.polygon_add(color, width_pt, &diamond);
            } else {
                layers.lines.polyline_add(color, width_pt, &[Vec2::new(tick_x, y - TICK_PT), Vec2::new(tick_x, y + TICK_PT)]);
            }
        }
    }
}
