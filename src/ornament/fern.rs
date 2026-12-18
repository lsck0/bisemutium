use super::{Bed, Fern, Layers, Ornament, SproutsOptions, all_free, leaf_hue_nm, sprouts};
use crate::{
    motif::{HAIRLINE_PT, ink},
    rng::Rng,
    shape::fern,
};

const SPROUTS: SproutsOptions = SproutsOptions { every_pt: 18.0, length_pt: (11.0, 19.0), angle_rad: (0.5, 0.9) };
const CURL: (f64, f64) = (0.15, 0.4);
const DEPTH: u32 = 2;
const WIDTH: [f64; DEPTH as usize + 1] = [0.9, 0.6, 0.45];

impl Ornament for Fern {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, SPROUTS) {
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
