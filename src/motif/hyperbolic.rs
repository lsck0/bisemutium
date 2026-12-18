use std::{
    collections::HashSet,
    f64::consts::{PI, TAU},
};

use super::{HAIRLINE_PT, Hyperbolic, Motif, ink, oxide_nm_pick, tint};
use crate::{
    geometry::{Vec2, round_to_i64},
    pdf::{Batch, Painter},
    rng::Rng,
    shape::{centroid, circumcenter},
};

const SCHLAFLI: [(usize, usize); 5] = [(7, 3), (5, 4), (4, 5), (6, 4), (8, 3)];
const TILE_SIZE_MIN_PT: f64 = 2.2;
const ARC_SEGMENT_PT: f64 = 2.0;
const TILE_COUNT_MAX: usize = 4000;
const OXIDE_PARITY_NM: f64 = 70.0;
const FADE_POWER: i32 = 4;
const FADE_AT_RIM: f64 = 0.45;
const RIM_FADE: f64 = 0.3;
const ORIGIN_RADIUS: f64 = 1e-9;
/// tiles are told apart by their centroid rounded to this many steps per disc radius
const TILE_KEY_STEPS: f64 = 1e5;

fn geodesic(p: Vec2, q: Vec2) -> Option<(Vec2, f64)> {
    let anchor = if p.length() > ORIGIN_RADIUS { p } else { q };
    let inverse = anchor * (1.0 / (anchor.x * anchor.x + anchor.y * anchor.y));
    circumcenter(p, q, inverse).map(|c| (c, (c - p).length()))
}

/// the reflection across the geodesic through `from` and `to`: an inversion in its circle, or a mirror in its diameter
fn reflection(from: Vec2, to: Vec2) -> impl Fn(Vec2) -> Vec2 {
    let circle = geodesic(from, to);
    let axis = (to - from) * (1.0 / (to - from).length());
    move |point| match circle {
        Some((center, radius)) => {
            let offset = point - center;
            center + offset * (radius * radius / (offset.x * offset.x + offset.y * offset.y))
        }
        None => axis * (2.0 * (axis.x * point.x + axis.y * point.y)) - point,
    }
}

fn arc(p: Vec2, q: Vec2, segment: f64) -> Vec<Vec2> {
    match geodesic(p, q) {
        Some((c, r)) => {
            let (a0, mut a1) = ((p.y - c.y).atan2(p.x - c.x), (q.y - c.y).atan2(q.x - c.x));
            if a1 - a0 > PI {
                a1 -= TAU;
            } else if a0 - a1 > PI {
                a1 += TAU;
            }
            let segments = ((a1 - a0).abs() * r / segment).ceil().max(1.0) as usize;
            (1..=segments).map(|s| c + Vec2::from_angle(a0 + (a1 - a0) * s as f64 / segments as f64) * r).collect()
        }
        None => vec![q],
    }
}

fn tile_key(tile: &[Vec2]) -> (i64, i64) {
    let c = centroid(tile);
    (round_to_i64(c.x * TILE_KEY_STEPS), round_to_i64(c.y * TILE_KEY_STEPS))
}

impl Motif for Hyperbolic {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let (sides, degree) = SCHLAFLI[rng.index(0, SCHLAFLI.len())];
        let (p, q) = (sides as f64, degree as f64);
        let tile_size_min = TILE_SIZE_MIN_PT / radius_pt;
        let oxide_nm = oxide_nm_pick(rng);
        let turn_rad = rng.range(0.0, TAU);
        let vertex_radius = ((PI / p + PI / q).cos() / (PI / p - PI / q).cos()).sqrt();
        let first: Vec<Vec2> = (0..sides).map(|i| Vec2::from_angle(TAU * i as f64 / p + turn_rad) * vertex_radius).collect();
        let mut seen: HashSet<(i64, i64)> = HashSet::from([tile_key(&first)]);
        let mut tiles: Vec<(Vec<Vec2>, bool)> = vec![(first, false)];
        let mut next = 0;
        while next < tiles.len() && tiles.len() < TILE_COUNT_MAX {
            let (tile, parity) = tiles[next].clone();
            next += 1;
            for i in 0..sides {
                let image: Vec<Vec2> = tile.iter().copied().map(reflection(tile[i], tile[(i + 1) % sides])).collect();
                let size = (image[0] - image[sides / 2]).length();
                if size < tile_size_min || !seen.insert(tile_key(&image)) {
                    continue;
                }
                tiles.push((image, !parity));
            }
        }
        let to_page = |z: Vec2| center + z * radius_pt;
        let (mut fills, mut lines) = (Batch::default(), Batch::default());
        let segment = ARC_SEGMENT_PT / radius_pt;
        for (tile, parity) in &tiles {
            let fade = centroid(tile).length().powi(FADE_POWER) * FADE_AT_RIM;
            let outline: Vec<Vec2> = (0..sides).flat_map(|i| arc(tile[i], tile[(i + 1) % sides], segment)).map(to_page).collect();
            let tile_oxide_nm = oxide_nm + if *parity { OXIDE_PARITY_NM } else { 0.0 };
            fills.polygon_add(tint(tile_oxide_nm, fade), 0.0, &outline);
            lines.polygon_add(ink(tile_oxide_nm, fade), HAIRLINE_PT, &outline);
        }
        lines.circle_add(ink(oxide_nm, RIM_FADE), HAIRLINE_PT, center, radius_pt);
        fills.fill(painter);
        lines.stroke(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (14.0, 90.0)
    }
}
