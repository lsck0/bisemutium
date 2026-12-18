use super::{Bed, Koch, Layers, Ornament, SproutsOptions, leaf_blade, sprouts};
use crate::rng::Rng;

const SPROUTS: SproutsOptions = SproutsOptions { every_pt: 14.0, length_pt: (8.0, 16.0), angle_rad: (0.55, 0.95) };

impl Ornament for Koch {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, SPROUTS) {
            let blade = leaf_blade(sprout.base, sprout.heading, sprout.length_pt);
            if layers.claim_free(bed.space, &blade, sprout.along(0.5), sprout.length_pt * 0.5) {
                layers.leaf_add(bed.palette, sprout.base, sprout.heading, sprout.length_pt, sprout.shade);
            }
        }
    }
}
