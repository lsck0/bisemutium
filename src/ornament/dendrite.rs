use super::{Bed, Dendrite, Layers, Ornament, SproutsOptions, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::dendrite,
};

const SPROUTS: SproutsOptions = SproutsOptions { every_pt: 16.0, length_pt: (9.0, 15.0), angle_rad: (0.6, 1.0) };
const DEPTH: u32 = 2;
const HUE_STEPS: usize = 3;
const HUE_STEP_NM: f64 = 20.0;

impl Ornament for Dendrite {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, SPROUTS) {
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
