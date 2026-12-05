use std::f64::consts::TAU;

use super::{Bed, Layers, Ornament, figures_place, oxide_pale};
use crate::{
    carrier::sample_index,
    color::saturated_color,
    geometry::Vec2,
    motif::{HAIRLINE_PT, PAPER, ink},
    rng::Rng,
    shape::{Solid, solid_project},
};

const COUNT_MAX: usize = 3;
const TRIES: usize = 24;
const ALONG_SHARE: (f64, f64) = (0.2, 0.95);
const THREAD_PT: (f64, f64) = (5.0, 11.0);
const RADIUS_PT: (f64, f64) = (3.8, 5.8);
const PITCH_RAD: (f64, f64) = (0.3, 0.7);
const HUE_OFFSET_NM: f64 = -45.0;
const HUE_JITTER_NM: f64 = 20.0;

pub struct Solids;

pub const ORNAMENT: &dyn Ornament = &Solids;

impl Ornament for Solids {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let strands: Vec<_> = bed.growth.strands.iter().collect();
        figures_place(&strands, rng, TRIES, COUNT_MAX, |rng, strand| {
            if strand.last() < 2 {
                return false;
            }
            let top = strand.points[sample_index(strand, rng.range_of(ALONG_SHARE))];
            let radius_pt = rng.range_of(RADIUS_PT);
            let thread_pt = rng.range_of(THREAD_PT);
            let center = top - Vec2::new(rng.jitter() * 1.5, thread_pt + radius_pt);
            if !bed.space.is_free(top) || !layers.claim_clear(bed.space, center, radius_pt) {
                return false;
            }
            let solid = Solid::ALL[rng.index(0, Solid::ALL.len())];
            let (edges, silhouette) = solid_project(solid, center, radius_pt, rng.range(0.0, TAU), rng.range_of(PITCH_RAD));
            let hue_nm = bed.palette.accent_nm + HUE_OFFSET_NM + rng.jitter() * HUE_JITTER_NM;
            layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT * 0.8, &[top, center]);
            layers.accents.polygon_add(oxide_pale(hue_nm, 0.12), 0.0, &silhouette);
            let near = ink(hue_nm, 0.0);
            let far = saturated_color(hue_nm).scale(0.7).mix(PAPER, 0.35);
            for (edge, depth) in edges {
                let (color, width_pt) = if depth >= 0.0 { (near, HAIRLINE_PT * 0.9) } else { (far, HAIRLINE_PT * 0.5) };
                layers.overlines.polyline_add(color, width_pt, &edge);
            }
            true
        });
    }
}
