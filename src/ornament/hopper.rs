use super::{Bed, Layers, Ornament, Place, sprouts};
use crate::{
    color::oxide_color,
    motif::{HAIRLINE_PT, PAPER, ink},
    rng::Rng,
    shape::hopper,
};

const EVERY_PT: f64 = 15.0;
const LENGTH_PT: (f64, f64) = (8.0, 14.0);
const ANGLE: (f64, f64) = (0.5, 0.9);
const ASPECT: f64 = 1.7;
const TERRACES: usize = 3;
const TERRACE_HUE_STEP_NM: f64 = 45.0;
const HUE_JITTER_NM: f64 = 8.0;
const STEM_VERTEX: usize = 3;

pub struct Hopper;

pub const ORNAMENT: &dyn Ornament = &Hopper;

impl Ornament for Hopper {
    fn grows_in(&self, _: Place) -> bool {
        true
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, EVERY_PT, LENGTH_PT, ANGLE) {
            let radius_pt = sprout.length_pt * 0.5 / ASPECT;
            let center = sprout.along(0.5);
            let terraces = hopper(center, sprout.heading, radius_pt, ASPECT, TERRACES);
            if !layers.claim_free(bed.space, &terraces[0], center, sprout.length_pt * 0.5) {
                continue;
            }
            layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[sprout.base, terraces[0][STEM_VERTEX]]);
            for (i, terrace) in terraces.iter().enumerate() {
                let hue_nm = bed.palette.leaf_nm + TERRACE_HUE_STEP_NM * i as f64 + rng.jitter() * HUE_JITTER_NM;
                layers.foliage.polygon_add(oxide_color(hue_nm).mix(PAPER, 0.03 + 0.08 * sprout.shade), 0.0, terrace);
                layers.lines.polygon_add(ink(hue_nm, 0.15), HAIRLINE_PT * 0.6, terrace);
            }
        }
    }
}
