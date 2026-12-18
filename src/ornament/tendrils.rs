use super::{Bed, Layers, Ornament, Place, Tendrils, all_free, strand_vigor_scale};
use crate::{motif::HAIRLINE_PT, rng::Rng, shape::curl};

const EXTRA: usize = 2;
const RADIUS_PT: f64 = 4.0;
const TURNS: f64 = 1.6;
const STRAND_LENGTH_MIN_PT: f64 = 6.0;

impl Ornament for Tendrils {
    fn places(&self) -> &'static [Place] {
        &[Place::Banner, Place::Divider]
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let mut starts: Vec<_> =
            bed.growth.strands.iter().filter(|s| s.length_pt() >= STRAND_LENGTH_MIN_PT).map(|strand| (strand, strand.last(), 0.0)).collect();
        if let Some(main) = bed.growth.strands.first() {
            for _ in 0..EXTRA {
                let k = main.sample_index(rng.range(0.3, 0.9));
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
