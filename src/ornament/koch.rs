use super::{Bed, Layers, Ornament, Place, sprouts};
use crate::{rng::Rng, shape::lens};

const EVERY_PT: f64 = 14.0;
const LENGTH_PT: (f64, f64) = (8.0, 16.0);
const ANGLE: (f64, f64) = (0.55, 0.95);
const SAMPLES: usize = 4;

pub struct Koch;

pub const ORNAMENT: &dyn Ornament = &Koch;

impl Ornament for Koch {
    fn grows_in(&self, _: Place) -> bool {
        true
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, EVERY_PT, LENGTH_PT, ANGLE) {
            let outline = lens(sprout.base, sprout.heading, sprout.length_pt, 0.36, SAMPLES);
            let middle = (outline[SAMPLES / 2] + outline[outline.len() - SAMPLES / 2]) * 0.5;
            if layers.claim_free(bed.space, &outline, middle, sprout.length_pt * 0.5) {
                layers.leaf_add(bed.palette, sprout.base, sprout.heading, sprout.length_pt, sprout.shade);
            }
        }
    }
}
