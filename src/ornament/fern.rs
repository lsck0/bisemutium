use super::{Bed, Layers, Ornament, Place, all_free, leaf_hue_nm, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::fern,
};

const EVERY_PT: f64 = 18.0;
const LENGTH_PT: (f64, f64) = (11.0, 19.0);
const ANGLE: (f64, f64) = (0.5, 0.9);
const CURL: (f64, f64) = (0.15, 0.4);
const DEPTH: u32 = 2;
const WIDTH: [f64; 3] = [0.9, 0.6, 0.45];

pub struct Fern;

pub const ORNAMENT: &dyn Ornament = &Fern;

impl Ornament for Fern {
    fn grows_in(&self, _: Place) -> bool {
        true
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, EVERY_PT, LENGTH_PT, ANGLE) {
            let curl = rng.range_of(CURL) * rng.sign();
            let center = sprout.along(0.5);
            let radius_pt = sprout.length_pt * 0.55;
            if !layers.is_available(center, radius_pt) || !all_free(bed.space, &fern(sprout.base, sprout.heading, sprout.length_pt, curl, 0)[0].1) {
                continue;
            }
            let frond = fern(sprout.base, sprout.heading, sprout.length_pt, curl, DEPTH);
            if !layers.claim_free(bed.space, frond.iter().flat_map(|f| &f.1), center, radius_pt) {
                continue;
            }
            let color = ink(leaf_hue_nm(bed.palette, sprout.shade), 0.25 * sprout.shade);
            for (level, line) in &frond {
                layers.lines.polyline_add(color, HAIRLINE_PT * WIDTH[*level as usize] * 1.6, line);
            }
        }
    }
}
