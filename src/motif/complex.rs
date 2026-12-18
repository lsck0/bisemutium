use std::f64::consts::TAU;

use super::{Complex, HAIRLINE_PT, Motif, Shading, ink, oxide_nm_pick, points_scatter, scatter_spacing, tint};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    shape::{centroid, triangulate},
    space::Space,
};

const EDGE_STRETCH_MAX: f64 = 2.6;
const VERTEX_RADIUS_PT: f64 = 0.75;
const FILL_CHANCE: f64 = 0.3;
const SHADING: Shading = Shading { drift_nm_per_pt: (0.5, -0.5), fade_reach_pt: 50.0, fade_max: 0.75 };
const VERTEX_FADE_SHARE: f64 = 0.7;
/// a drawn complex is a triangulated disc: vertices evenly round its rim, scattered inside, about this many across
const DISC_SPACINGS_ACROSS: f64 = 9.0;
const DISC_SPACING_PT: (f64, f64) = (3.0, 14.0);
const DISC_RIM_JITTER: f64 = 0.15;
const DISC_INNER_SHARE: f64 = 0.86;
const DISC_INNER_SPACING_SHARE: f64 = 0.8;
const DISC_DARTS_PER_VERTEX: usize = 30;
const DISC_FADE_POWER: i32 = 3;

impl Motif for Complex {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let spacing_pt = (2.0 * radius_pt / DISC_SPACINGS_ACROSS).clamp(DISC_SPACING_PT.0, DISC_SPACING_PT.1);
        let rim_count = ((TAU * radius_pt / spacing_pt).round() as usize).max(6);
        let turn = rng.range(0.0, TAU);
        let mut points: Vec<Vec2> = (0..rim_count)
            .map(|k| {
                let angle = turn + TAU * (k as f64 + DISC_RIM_JITTER * rng.jitter()) / rim_count as f64;
                center + Vec2::from_angle(angle) * radius_pt
            })
            .collect();
        let inner_pt = radius_pt * DISC_INNER_SHARE;
        let inner_spacing_pt = spacing_pt * DISC_INNER_SPACING_SHARE;
        let darts = rim_count * DISC_DARTS_PER_VERTEX;
        for _ in 0..darts {
            let p = center + Vec2::from_angle(rng.range(0.0, TAU)) * (inner_pt * rng.unit().sqrt());
            if points.iter().all(|&q| (q - p).length() >= inner_spacing_pt) {
                points.push(p);
            }
        }
        let triangulation = triangulate(&points);
        let oxide_base_nm = oxide_nm_pick(rng);
        let oxide_of = |p: Vec2| SHADING.oxide_nm(oxide_base_nm, p - center);
        let fade_of = |p: Vec2| SHADING.fade_max * ((p - center).length() / radius_pt).powi(DISC_FADE_POWER);

        let (mut fills, mut lines, mut dots) = (Batch::default(), Batch::default(), Batch::default());
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for t in triangulation.triangles.as_chunks::<3>().0 {
            let [a, b, c] = [points[t[0]], points[t[1]], points[t[2]]];
            let middle = centroid(&[a, b, c]);
            if rng.chance(FILL_CHANCE) {
                fills.polygon_add(tint(oxide_of(middle), fade_of(middle)), 0.0, &[a, b, c]);
            }
            for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edges.push((i.min(j), i.max(j)));
            }
        }
        edges.sort_unstable();
        edges.dedup();
        for &(i, j) in &edges {
            let middle = (points[i] + points[j]) * 0.5;
            lines.polyline_add(ink(oxide_of(middle), fade_of(middle)), HAIRLINE_PT, &[points[i], points[j]]);
        }
        for &p in &points {
            dots.circle_add(ink(oxide_of(p), fade_of(p) * VERTEX_FADE_SHARE), 0.0, p, VERTEX_RADIUS_PT);
        }
        fills.fill(painter);
        lines.stroke(painter);
        dots.fill(painter);
    }

    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let (points, patches) = points_scatter(space, rng, density);
        let triangulation = triangulate(&points);
        let oxide_base_nm = oxide_nm_pick(rng);
        let oxide_of = |p: Vec2| SHADING.oxide_nm(oxide_base_nm, p);
        let fade_of = |p: Vec2| SHADING.fade(space, &patches, p);

        let (mut fills, mut lines, mut dots) = (Batch::default(), Batch::default(), Batch::default());
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for t in triangulation.triangles.as_chunks::<3>().0 {
            let [a, b, c] = [points[t[0]], points[t[1]], points[t[2]]];
            let middle = centroid(&[a, b, c]);
            let limit = scatter_spacing(space, middle) * EDGE_STRETCH_MAX;
            let longest = (a - b).length().max((b - c).length()).max((c - a).length());
            if !space.is_free(middle) || longest > limit {
                continue;
            }
            if rng.chance(FILL_CHANCE) {
                fills.polygon_add(tint(oxide_of(middle), fade_of(middle)), 0.0, &[a, b, c]);
            }
            for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edges.push((i.min(j), i.max(j)));
            }
        }
        edges.sort_unstable();
        edges.dedup();
        for &(i, j) in &edges {
            let middle = (points[i] + points[j]) * 0.5;
            lines.polyline_add(ink(oxide_of(middle), fade_of(middle)), HAIRLINE_PT, &[points[i], points[j]]);
        }
        for &p in &points {
            dots.circle_add(ink(oxide_of(p), fade_of(p) * VERTEX_FADE_SHARE), 0.0, p, VERTEX_RADIUS_PT);
        }
        fills.fill(painter);
        lines.stroke(painter);
        dots.fill(painter);
    }
}
