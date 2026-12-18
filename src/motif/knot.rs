use std::f64::consts::TAU;

use super::{Knot, Motif, PAPER, oxide_line, oxide_nm_pick};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
};

const KINDS: [(u32, u32); 9] = [(2, 3), (2, 5), (3, 4), (2, 7), (3, 5), (4, 5), (3, 7), (5, 6), (4, 7)];
const RADIUS_PER_KIND_PT: f64 = 9.0;
const TUBE: (f64, f64) = (0.3, 0.55);
const SAMPLES_PER_WIND: usize = 56;
const PIECE_SAMPLES: usize = 4;
const WIDTH_PER_RADIUS: f64 = 0.018;
const WIDTH_MIN_PT: f64 = 0.45;
const WIDTH_MAX_PT: f64 = 1.5;
const HALO_FACTOR: f64 = 3.4;
const OXIDE_SPAN_NM: f64 = 170.0;
/// pieces are drawn back to front in bands of depth: a band's halos, then its colours, each as one batch. The strands
/// at a crossing lie further apart in depth than a band is thick, so crossings keep their over and under.
const DEPTH_BANDS: f64 = 24.0;

impl Motif for Knot {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let kinds = ((radius_pt / RADIUS_PER_KIND_PT) as usize).clamp(1, KINDS.len());
        let (p, q) = KINDS[rng.index(0, kinds)];
        let tube = rng.range_of(TUBE);
        let width_pt = (radius_pt * WIDTH_PER_RADIUS).clamp(WIDTH_MIN_PT, WIDTH_MAX_PT);
        let major_pt = (radius_pt - width_pt * HALO_FACTOR * 0.5) / (1.0 + tube);
        let turn_rad = rng.range(0.0, TAU);
        let oxide_nm = oxide_nm_pick(rng);
        let samples = SAMPLES_PER_WIND * (p + q) as usize;
        let strand: Vec<(Vec2, f64)> = (0..=samples)
            .map(|i| {
                let t = TAU * i as f64 / samples as f64;
                let (around, through) = (f64::from(p) * t, f64::from(q) * t);
                (center + Vec2::from_angle(around + turn_rad) * (major_pt * (1.0 + tube * through.cos())), through.sin())
            })
            .collect();
        let mut pieces: Vec<(f64, usize)> = (0..samples)
            .step_by(PIECE_SAMPLES)
            .map(|start| {
                let end = (start + PIECE_SAMPLES).min(samples);
                let depth = strand[start..=end].iter().map(|s| s.1).sum::<f64>() / (end - start + 1) as f64;
                (depth, start)
            })
            .collect();
        pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
        let band_of = |depth: f64| (f64::midpoint(depth, 1.0) * DEPTH_BANDS) as i32;
        let (mut halos, mut colors) = (Batch::default(), Batch::default());
        let mut points = Vec::with_capacity(PIECE_SAMPLES + 1);
        for (i, &(depth, start)) in pieces.iter().enumerate() {
            let end = (start + PIECE_SAMPLES).min(samples);
            points.clear();
            points.extend(strand[start..=end].iter().map(|s| s.0));
            halos.polyline_add(PAPER, width_pt * HALO_FACTOR, &points);
            colors.polyline_add(oxide_line(oxide_nm + start as f64 / samples as f64 * OXIDE_SPAN_NM), width_pt, &points);
            if pieces.get(i + 1).is_none_or(|next| band_of(next.0) != band_of(depth)) {
                painter.line_cap_set_butt();
                halos.stroke(painter);
                painter.line_cap_set_round();
                colors.stroke(painter);
            }
        }
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (12.0, 80.0)
    }
}
