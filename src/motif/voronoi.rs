use super::{HAIRLINE_PT, Motif, fade_by_clearance, ink, oxide_nm_pick, points_scatter, tint, triangulate};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    shape::circumcenter,
    space::Space,
};

const CELL_REACH_PT: f64 = 42.0;
const FILL_CHANCE: f64 = 0.35;
const SITE_RADIUS_PT: f64 = 0.6;
const FADE_REACH_PT: f64 = 50.0;
const OXIDE_PER_PT_NM: f64 = 0.5;
const FADE_MAX: f64 = 0.75;
const SITE_FADE_SHARE: f64 = 0.7;

const fn halfedge_next(e: usize) -> usize {
    if e % 3 == 2 { e - 2 } else { e + 1 }
}

pub struct Voronoi;

pub const MOTIF: &dyn Motif = &Voronoi;

impl Motif for Voronoi {
    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let points = points_scatter(space, rng, density);
        if points.len() < 3 {
            return;
        }
        let triangulation = triangulate(&points);
        let triangles = triangulation.triangles.as_chunks::<3>().0;
        let centers: Vec<Vec2> = triangles
            .iter()
            .map(|t| circumcenter(points[t[0]], points[t[1]], points[t[2]]).unwrap_or(Vec2::new(f64::INFINITY, f64::INFINITY)))
            .collect();
        let oxide_base_nm = oxide_nm_pick(rng);
        let oxide_of = |p: Vec2| oxide_base_nm + (p.x + p.y) * OXIDE_PER_PT_NM;
        let fade_of = |p: Vec2| fade_by_clearance(space, p, FADE_REACH_PT) * FADE_MAX;

        let mut on_hull = vec![false; points.len()];
        for &h in &triangulation.hull {
            on_hull[h] = true;
        }
        let mut corners: Vec<(usize, f64, usize)> = Vec::with_capacity(triangles.len() * 3);
        for (index, t) in triangles.iter().enumerate() {
            for &site in t {
                let offset = centers[index] - points[site];
                corners.push((site, offset.y.atan2(offset.x), index));
            }
        }
        corners.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));

        let (mut fills, mut lines, mut dots) = (Batch::default(), Batch::default(), Batch::default());
        let mut kept = vec![false; points.len()];
        let mut cell = Vec::new();
        for group in corners.chunk_by(|a, b| a.0 == b.0) {
            let site_index = group[0].0;
            let site = points[site_index];
            cell.clear();
            cell.extend(group.iter().map(|c| centers[c.2]));
            if on_hull[site_index] || cell.iter().any(|&c| (c - site).length() > CELL_REACH_PT || !space.is_free(c)) {
                continue;
            }
            kept[site_index] = true;
            if rng.chance(FILL_CHANCE) {
                fills.polygon_add(tint(oxide_of(site), fade_of(site)), 0.0, &cell);
            }
            dots.circle_add(ink(oxide_of(site), fade_of(site) * SITE_FADE_SHARE), 0.0, site, SITE_RADIUS_PT);
        }
        for (e, &opposite) in triangulation.halfedges.iter().enumerate() {
            if opposite == delaunator::EMPTY || opposite < e {
                continue;
            }
            let (left, right) = (triangulation.triangles[e], triangulation.triangles[halfedge_next(e)]);
            if !kept[left] && !kept[right] {
                continue;
            }
            let (from, to) = (centers[e / 3], centers[opposite / 3]);
            let middle = (from + to) * 0.5;
            lines.polyline_add(ink(oxide_of(middle), fade_of(middle)), HAIRLINE_PT, &[from, to]);
        }
        fills.fill(painter);
        lines.stroke(painter);
        dots.fill(painter);
    }
}
