use super::{HAIRLINE_PT, Motif, Shading, Voronoi, ink, oxide_nm_pick, points_scatter, tint};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    shape::voronoi,
    space::Space,
};

const CELL_REACH_PT: f64 = 42.0;
const FILL_CHANCE: f64 = 0.35;
const SITE_RADIUS_PT: f64 = 0.6;
const SHADING: Shading = Shading { drift_nm_per_pt: (0.5, 0.5), fade_reach_pt: 50.0, fade_max: 0.75 };
const SITE_FADE_SHARE: f64 = 0.7;

const fn halfedge_next(e: usize) -> usize {
    if e % 3 == 2 { e - 2 } else { e + 1 }
}

impl Motif for Voronoi {
    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let (points, patches) = points_scatter(space, rng, density);
        let Some(diagram) = voronoi(&points) else { return };
        let oxide_base_nm = oxide_nm_pick(rng);
        let oxide_of = |p: Vec2| SHADING.oxide_nm(oxide_base_nm, p);
        let fade_of = |p: Vec2| SHADING.fade(space, &patches, p);
        let (mut fills, mut lines, mut dots) = (Batch::default(), Batch::default(), Batch::default());
        let mut kept = vec![false; points.len()];
        for (site_index, cell) in &diagram.cells {
            let site = points[*site_index];
            if cell.iter().any(|&c| (c - site).length() > CELL_REACH_PT || !space.is_free(c)) {
                continue;
            }
            kept[*site_index] = true;
            if rng.chance(FILL_CHANCE) {
                fills.polygon_add(tint(oxide_of(site), fade_of(site)), 0.0, cell);
            }
            dots.circle_add(ink(oxide_of(site), fade_of(site) * SITE_FADE_SHARE), 0.0, site, SITE_RADIUS_PT);
        }
        let triangulation = &diagram.triangulation;
        for (e, &opposite) in triangulation.halfedges.iter().enumerate() {
            if opposite == delaunator::EMPTY || opposite < e {
                continue;
            }
            let (left, right) = (triangulation.triangles[e], triangulation.triangles[halfedge_next(e)]);
            let (Some(from), Some(to)) = (diagram.centers[e / 3], diagram.centers[opposite / 3]) else { continue };
            if !kept[left] && !kept[right] {
                continue;
            }
            let middle = (from + to) * 0.5;
            lines.polyline_add(ink(oxide_of(middle), fade_of(middle)), HAIRLINE_PT, &[from, to]);
        }
        fills.fill(painter);
        lines.stroke(painter);
        dots.fill(painter);
    }
}
