use super::{Bed, Layers, Ornament, Place, all_free, curl, strand_vigor_scale};
use crate::{carrier::sample_index, motif::HAIRLINE_PT, rng::Rng};

const EXTRA: usize = 2;
const RADIUS_PT: f64 = 4.0;
const TURNS: f64 = 1.6;
const STRAND_LENGTH_MIN_PT: f64 = 6.0;

pub struct Tendrils;

pub const ORNAMENT: &dyn Ornament = &Tendrils;

impl Ornament for Tendrils {
    fn grows_in(&self, place: Place) -> bool {
        matches!(place, Place::Banner | Place::Divider)
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let mut starts = Vec::new();
        for strand in bed.growth.strands.iter().filter(|s| s.length_pt() >= STRAND_LENGTH_MIN_PT) {
            starts.push((strand, strand.last(), 0.0));
        }
        if let Some(main) = bed.growth.strands.first() {
            for _ in 0..EXTRA {
                let k = sample_index(main, rng.range(0.3, 0.9));
                starts.push((main, k, rng.jitter() * 0.5 + 0.8));
            }
        }
        for (strand, k, departure) in starts {
            let turn = rng.sign();
            let points = curl(strand.points[k], strand.heading(k) + departure * turn, turn, RADIUS_PT * strand_vigor_scale(strand), TURNS);
            if all_free(bed.space, &points[1..]) {
                layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &points);
            }
        }
    }
}
