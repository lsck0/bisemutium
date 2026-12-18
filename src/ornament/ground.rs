use super::{Bed, Ground, Layers, Ornament, Place, all_free};
use crate::{
    carrier::Root,
    color::saturated_nm,
    geometry::Vec2,
    motif::{HAIRLINE_PT, ink, tint},
    rng::Rng,
    shape::pebbles,
};

const HALF_WIDTH: f64 = 1.9;
const HEIGHT: f64 = 0.45;
const HUE_OFFSET_NM: f64 = 60.0;
const HUE_JITTER_NM: f64 = 25.0;

impl Ornament for Ground {
    fn places(&self) -> &'static [Place] {
        &[Place::Banner]
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let Root { center, radius_pt, .. } = bed.root;
        if radius_pt <= 0.0 {
            return;
        }
        let foot = center - Vec2::new(0.0, radius_pt * 0.97);
        let cell_pt = (radius_pt * 0.12).max(1.8);
        for (pebble, depth) in pebbles(rng, foot, radius_pt * HALF_WIDTH, radius_pt * HEIGHT, cell_pt) {
            if !all_free(bed.space, &pebble) {
                continue;
            }
            let hue_nm = saturated_nm(bed.palette.leaf_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM);
            layers.foliage_outlined.outlined_add(tint(hue_nm, 0.03 + 0.25 * depth), ink(hue_nm, 0.15 + 0.35 * depth), HAIRLINE_PT * 0.7, &pebble);
        }
    }
}
