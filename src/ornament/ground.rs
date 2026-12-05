use super::{Bed, Layers, Ornament, Place, all_free};
use crate::{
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

pub struct Ground;

pub const ORNAMENT: &dyn Ornament = &Ground;

impl Ornament for Ground {
    fn grows_in(&self, place: Place) -> bool {
        place == Place::Banner
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let foot = bed.root - Vec2::new(0.0, bed.root_radius_pt * 0.97);
        let cell_pt = (bed.root_radius_pt * 0.12).max(1.8);
        for (pebble, depth) in pebbles(rng, foot, bed.root_radius_pt * HALF_WIDTH, bed.root_radius_pt * HEIGHT, cell_pt) {
            if !all_free(bed.space, &pebble) {
                continue;
            }
            let hue_nm = saturated_nm(bed.palette.leaf_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM);
            layers.foliage.polygon_add(tint(hue_nm, 0.03 + 0.25 * depth), 0.0, &pebble);
            layers.lines.polygon_add(ink(hue_nm, 0.15 + 0.35 * depth), HAIRLINE_PT * 0.7, &pebble);
        }
    }
}
