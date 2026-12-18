use super::{Bed, Layers, Ornament, Sierpinski, SproutsOptions, leaf_hue_nm, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink, tint},
    rng::Rng,
    shape::sierpinski,
};

const SPROUTS: SproutsOptions = SproutsOptions { every_pt: 15.0, length_pt: (7.0, 12.0), angle_rad: (0.6, 1.0) };
const STALK_SHARE: f64 = 0.15;
/// sprouts from this length on get a third level of triangles
const DEPTH_DEEP_MIN_PT: f64 = 6.5;

impl Ornament for Sierpinski {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, SPROUTS) {
            let base = sprout.along(STALK_SHARE);
            let depth = if sprout.length_pt >= DEPTH_DEEP_MIN_PT { 3 } else { 2 };
            let triangles = sierpinski(base, sprout.heading, sprout.length_pt * (1.0 - STALK_SHARE), depth);
            if !layers.claim_free(bed.space, triangles.iter().flatten(), sprout.along(0.55), sprout.length_pt * 0.5) {
                continue;
            }
            layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[sprout.base, base]);
            let fill = tint(leaf_hue_nm(bed.palette, sprout.shade), 0.25 * sprout.shade);
            let line = ink(bed.palette.leaf_nm, 0.2);
            for triangle in &triangles {
                layers.foliage_outlined.outlined_add(fill, line, HAIRLINE_PT * 0.4, triangle);
            }
        }
    }
}
