use super::{HAIRLINE_PT, Motif, fade_by_clearance, ink, oxide_nm_pick, points_scatter, scatter_spacing, tint, triangulate};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    space::Space,
};

const EDGE_STRETCH_MAX: f64 = 2.6;
const VERTEX_RADIUS_PT: f64 = 0.75;
const FILL_CHANCE: f64 = 0.3;
const FADE_REACH_PT: f64 = 50.0;
const OXIDE_PER_PT_NM: f64 = 0.5;
const FADE_MAX: f64 = 0.75;
const VERTEX_FADE_SHARE: f64 = 0.7;

pub struct Complex;

pub const MOTIF: &dyn Motif = &Complex;

impl Motif for Complex {
    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let points = points_scatter(space, rng, density);
        let triangulation = triangulate(&points);
        let oxide_base_nm = oxide_nm_pick(rng);
        let oxide_of = |p: Vec2| oxide_base_nm + (p.x - p.y) * OXIDE_PER_PT_NM;
        let fade_of = |p: Vec2| fade_by_clearance(space, p, FADE_REACH_PT) * FADE_MAX;

        let (mut fills, mut lines, mut dots) = (Batch::default(), Batch::default(), Batch::default());
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for t in triangulation.triangles.as_chunks::<3>().0 {
            let [a, b, c] = [points[t[0]], points[t[1]], points[t[2]]];
            let centroid = (a + b + c) * (1.0 / 3.0);
            let limit = scatter_spacing(space, centroid) * EDGE_STRETCH_MAX;
            let longest = (a - b).length().max((b - c).length()).max((c - a).length());
            if !space.is_free(centroid) || longest > limit {
                continue;
            }
            if rng.chance(FILL_CHANCE) {
                fills.polygon_add(tint(oxide_of(centroid), fade_of(centroid)), 0.0, &[a, b, c]);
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
