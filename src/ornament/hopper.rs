use super::{Bed, Hopper, Layers, Ornament, SproutsOptions, sprouts};
use crate::{
    color::oxide_color,
    motif::{HAIRLINE_PT, PAPER, ink},
    rng::Rng,
    shape::{HOPPER_BACK_VERTEX, hopper},
};

const SPROUTS: SproutsOptions = SproutsOptions { every_pt: 15.0, length_pt: (8.0, 14.0), angle_rad: (0.5, 0.9) };
const ASPECT: f64 = 1.7;
const TERRACES: usize = 3;
const TERRACE_HUE_STEP_NM: f64 = 45.0;
const HUE_JITTER_NM: f64 = 8.0;

impl Ornament for Hopper {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        for sprout in sprouts(bed, rng, SPROUTS) {
            let radius_pt = sprout.length_pt * 0.5 / ASPECT;
            let center = sprout.along(0.5);
            let terraces = hopper(center, sprout.heading, radius_pt, ASPECT, TERRACES);
            if !layers.claim_free(bed.space, &terraces[0], center, sprout.length_pt * 0.5) {
                continue;
            }
            layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[sprout.base, terraces[0][HOPPER_BACK_VERTEX]]);
            for (i, terrace) in terraces.iter().enumerate() {
                let hue_nm = bed.palette.leaf_nm + TERRACE_HUE_STEP_NM * i as f64 + rng.jitter() * HUE_JITTER_NM;
                layers.foliage.polygon_add(oxide_color(hue_nm).mix(PAPER, 0.03 + 0.08 * sprout.shade), 0.0, terrace);
                layers.lines.polygon_add(ink(hue_nm, 0.15), HAIRLINE_PT * 0.6, terrace);
            }
        }
    }
}
