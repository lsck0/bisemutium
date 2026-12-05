use super::{Bed, Layers, Ornament, Place, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::dendrite,
};

const EVERY_PT: f64 = 16.0;
const LENGTH_PT: (f64, f64) = (9.0, 15.0);
const ANGLE: (f64, f64) = (0.6, 1.0);
const DEPTH: u32 = 2;
const HUE_STEPS: usize = 3;
const HUE_STEP_NM: f64 = 20.0;

pub struct Dendrite;

pub const ORNAMENT: &dyn Ornament = &Dendrite;

impl Ornament for Dendrite {
    fn grows_in(&self, _: Place) -> bool {
        true
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, EVERY_PT, LENGTH_PT, ANGLE) {
            let segments = dendrite(sprout.base, sprout.heading, sprout.length_pt, DEPTH);
            if !layers.claim_free(bed.space, segments.iter().flatten(), sprout.along(0.5), sprout.length_pt * 0.55) {
                continue;
            }
            for (i, segment) in segments.iter().enumerate() {
                let hue_nm = bed.palette.leaf_nm + HUE_STEP_NM * (i % HUE_STEPS) as f64;
                layers.lines.polyline_add(ink(hue_nm, 0.25 * sprout.shade), HAIRLINE_PT * 1.2, segment);
            }
        }
    }
}
