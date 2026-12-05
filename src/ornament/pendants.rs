use super::{Bed, Layers, Ornament, all_free};
use crate::{carrier::sample_index, color::saturated_color, geometry::Vec2, motif::HAIRLINE_PT, rng::Rng, shape::phyllotaxis};

const COUNT: usize = 4;
const ALONG_SHARE: (f64, f64) = (0.25, 0.95);
const LENGTH_PT: (f64, f64) = (6.0, 13.0);
const THREAD_SAMPLES: i32 = 8;
const HEAD_RADIUS_PT: (f64, f64) = (1.6, 2.6);

pub struct Pendants;

pub const ORNAMENT: &dyn Ornament = &Pendants;

impl Ornament for Pendants {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let Some(main) = bed.growth.strands.first() else { return };
        for _ in 0..COUNT {
            let top = main.points[sample_index(main, rng.range_of(ALONG_SHARE))];
            let length_pt = rng.range_of(LENGTH_PT);
            let sway = rng.jitter() * 0.25;
            let thread: Vec<Vec2> = (0..=THREAD_SAMPLES)
                .map(|i| {
                    let t = f64::from(i) / f64::from(THREAD_SAMPLES);
                    top + Vec2::new(sway * length_pt * t * t + 1.5 * t, -length_pt * t)
                })
                .collect();
            let end = thread[thread.len() - 1];
            let head_radius_pt = rng.range_of(HEAD_RADIUS_PT);
            let head = end - Vec2::new(0.0, head_radius_pt);
            let seeds = phyllotaxis(head, head_radius_pt, 13);
            if all_free(bed.space, thread.iter().chain(seeds.iter().map(|s| &s.0))) {
                layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT * 0.8, &thread);
                layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT * 0.8, &[end, head]);
                for (i, (at, radius_pt)) in seeds.into_iter().enumerate() {
                    let color = saturated_color(bed.palette.accent_nm + 25.0 + i as f64 * 3.0).scale(0.8);
                    layers.accents.circle_add(color, 0.0, at, radius_pt);
                }
            }
        }
    }
}
