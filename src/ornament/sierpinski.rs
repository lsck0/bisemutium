use super::{Bed, Layers, Ornament, Place, leaf_hue_nm, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink, tint},
    rng::Rng,
    shape::sierpinski,
};

const EVERY_PT: f64 = 15.0;
const LENGTH_PT: (f64, f64) = (7.0, 12.0);
const ANGLE: (f64, f64) = (0.6, 1.0);
const STALK_SHARE: f64 = 0.15;

pub struct Sierpinski;

pub const ORNAMENT: &dyn Ornament = &Sierpinski;

impl Ornament for Sierpinski {
    fn grows_in(&self, _: Place) -> bool {
        true
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, EVERY_PT, LENGTH_PT, ANGLE) {
            let base = sprout.along(STALK_SHARE);
            let depth = if sprout.length_pt >= 6.5 { 3 } else { 2 };
            let triangles = sierpinski(base, sprout.heading, sprout.length_pt - sprout.length_pt * STALK_SHARE, depth);
            if !layers.claim_free(bed.space, triangles.iter().flatten(), sprout.along(0.55), sprout.length_pt * 0.5) {
                continue;
            }
            layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[sprout.base, base]);
            let fill = tint(leaf_hue_nm(bed.palette, sprout.shade), 0.25 * sprout.shade);
            let line = ink(bed.palette.leaf_nm, 0.2);
            for triangle in &triangles {
                layers.foliage.polygon_add(fill, 0.0, triangle);
                layers.lines.polygon_add(line, HAIRLINE_PT * 0.4, triangle);
            }
        }
    }
}
