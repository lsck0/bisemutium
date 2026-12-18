use std::f64::consts::FRAC_PI_2;

use super::{Bed, GAP_PT, Layers, Ornament, Place, Stars};
use crate::{
    color::saturated_color,
    geometry::Vec2,
    motif::{GOLD, PAPER},
    rng::Rng,
    shape::{sparkle, star_polygon},
};

const TRIES: usize = 480;
const STRAND_STRIDE: usize = 4;
const REACH_PT: f64 = 34.0;
const CHANCE_MAX: f64 = 0.5;
const RADIUS_PT: (f64, f64) = (1.2, 3.4);
const HUE_JITTER_NM: f64 = 20.0;
const JEWEL_CHANCE: f64 = 0.25;
const SPARKLE_CHANCE: f64 = 0.45;
const POLYGON_CHANCE: f64 = 0.25;
const POLYGONS: [(u32, u32); 3] = [(5, 2), (7, 3), (8, 3)];

impl Ornament for Stars {
    fn places(&self) -> &'static [Place] {
        &Place::ROOMY
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let region = bed.region;
        for _ in 0..TRIES {
            let center = Vec2::new(rng.range(region.x0_pt, region.x1_pt), rng.range(region.y0_pt, region.y1_pt));
            let near_pt = bed
                .growth
                .strands
                .iter()
                .flat_map(|s| s.points.iter().step_by(STRAND_STRIDE))
                .map(|&point| (point - center).length())
                .fold(f64::INFINITY, f64::min);
            let radius_pt = rng.range_of(RADIUS_PT);
            if !rng.chance((-near_pt / REACH_PT).exp() * CHANCE_MAX)
                || bed.space.clearance(center) < radius_pt + GAP_PT
                || !layers.claim(center, radius_pt)
            {
                continue;
            }
            let jewel = if rng.chance(JEWEL_CHANCE) { saturated_color(bed.palette.accent_nm + rng.jitter() * HUE_JITTER_NM) } else { GOLD };
            let color = jewel.scale(0.85).mix(PAPER, (near_pt / (3.0 * REACH_PT)).min(0.4));
            let roll = rng.unit();
            if roll < SPARKLE_CHANCE {
                layers.accents.polygon_add(color, 0.0, &sparkle(center, radius_pt, 4, 0.28, rng.range(0.0, FRAC_PI_2)));
            } else if roll < SPARKLE_CHANCE + POLYGON_CHANCE {
                let (n, k) = POLYGONS[rng.index(0, POLYGONS.len())];
                layers.accents.polygon_add(color, 0.0, &star_polygon(center, radius_pt * 0.8, n, k, rng.range(0.0, FRAC_PI_2)));
            } else {
                layers.accents.circle_add(color, 0.0, center, radius_pt * 0.35);
            }
        }
    }
}
