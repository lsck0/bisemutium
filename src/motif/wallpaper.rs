use std::f64::consts::{PI, TAU};

use super::{HAIRLINE_PT, Motif, Patches, Shading, Wallpaper, ink, oxide_nm_pick, tint};
use crate::{
    geometry::{SQRT3_HALF, Vec2},
    pdf::{Batch, Painter},
    rng::Rng,
    space::Space,
};

/// A wallpaper group by its point group: rotations of `order`, and with `mirror` reflections across a line at that
/// angle. Order 4 tiles a square lattice, the others a hexagonal one.
struct Group {
    order: u32,
    mirror: Option<f64>,
}

const GROUPS: [Group; 7] = [
    Group { order: 3, mirror: None },
    Group { order: 3, mirror: Some(0.0) },
    Group { order: 3, mirror: Some(PI / 6.0) },
    Group { order: 4, mirror: None },
    Group { order: 4, mirror: Some(0.0) },
    Group { order: 6, mirror: None },
    Group { order: 6, mirror: Some(0.0) },
];
const SPACING_PT: (f64, f64) = (30.0, 52.0);
const GLYPH_POINTS_MIN: usize = 3;
const GLYPH_POINTS_MAX: usize = 5;
const GLYPH_REACH: (f64, f64) = (0.08, 0.5);
const FILL_GLYPH_POINTS: usize = 3;
const FILL_GLYPH_SCALE: f64 = 0.8;
const FILL_CHANCE: f64 = 0.85;
const SHADING: Shading = Shading { drift_nm_per_pt: (0.4, -0.4), fade_reach_pt: 40.0, fade_max: 0.8 };
const MIRROR_OXIDE_SHIFT_NM: f64 = 40.0;
const STROKE_WIDTH_PT: f64 = HAIRLINE_PT * 1.5;

#[derive(Clone, Copy)]
struct Operation {
    angle: f64,
    reflect: bool,
}

impl Operation {
    fn apply(self, v: Vec2) -> Vec2 {
        if self.reflect { Vec2::new(v.x, -v.y).rotate(self.angle) } else { v.rotate(self.angle) }
    }
}

fn point_group(order: u32, mirror: Option<f64>) -> Vec<Operation> {
    let step = TAU / f64::from(order);
    let mut operations: Vec<Operation> = (0..order).map(|k| Operation { angle: step * f64::from(k), reflect: false }).collect();
    if let Some(axis) = mirror {
        operations.extend((0..order).map(|k| Operation { angle: 2.0 * axis + step * f64::from(k), reflect: true }));
    }
    operations
}

fn glyph(rng: &mut Rng, wedge: f64, offset: f64, spacing_pt: f64, count: usize) -> Vec<Vec2> {
    let mut points: Vec<(f64, Vec2)> = (0..count)
        .map(|_| {
            let angle = offset + rng.range(0.0, wedge);
            (angle, Vec2::from_angle(angle) * (spacing_pt * rng.range_of(GLYPH_REACH)))
        })
        .collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points.into_iter().map(|p| p.1).collect()
}

impl Motif for Wallpaper {
    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let patches = Patches::create(rng, density, space);
        let Group { order, mirror } = GROUPS[rng.index(0, GROUPS.len())];
        let hexagonal = order != 4;
        let operations = point_group(order, mirror);
        let spacing_pt = rng.range_of(SPACING_PT);
        let wedge = if mirror.is_some() { PI / f64::from(order) } else { TAU / f64::from(order) };
        let offset = mirror.unwrap_or(0.0);
        let glyph_points = rng.index(GLYPH_POINTS_MIN, GLYPH_POINTS_MAX + 1);
        let stroke_glyph = glyph(rng, wedge, offset, spacing_pt, glyph_points);
        let fill_glyph = glyph(rng, wedge, offset, spacing_pt * FILL_GLYPH_SCALE, FILL_GLYPH_POINTS);
        let turn_rad = rng.range(0.0, TAU);
        let basis = (
            Vec2::new(spacing_pt, 0.0).rotate(turn_rad),
            if hexagonal { Vec2::new(spacing_pt * 0.5, spacing_pt * SQRT3_HALF) } else { Vec2::new(0.0, spacing_pt) }.rotate(turn_rad),
        );
        let oxide_base_nm = oxide_nm_pick(rng);

        let origin = Vec2::new(space.width_pt(), space.height_pt()) * 0.5;
        let reach = ((space.width_pt().hypot(space.height_pt()) / (spacing_pt * SQRT3_HALF)) * 0.5).ceil() as i32 + 1;
        let (mut fills, mut lines) = (Batch::default(), Batch::default());
        let mut copy = Vec::with_capacity(GLYPH_POINTS_MAX);
        for j in -reach..=reach {
            for i in -reach..=reach {
                let at = origin + basis.0 * f64::from(i) + basis.1 * f64::from(j);
                if !space.is_free(at) || !patches.keeps(at) {
                    continue;
                }
                let fade = SHADING.fade(space, &patches, at);
                let oxide_nm = SHADING.oxide_nm(oxide_base_nm, at);
                let filled = rng.chance(FILL_CHANCE);
                for &operation in &operations {
                    let placed = |glyph: &[Vec2], copy: &mut Vec<Vec2>| {
                        copy.clear();
                        copy.extend(glyph.iter().map(|&p| at + operation.apply(p).rotate(turn_rad)));
                        copy.iter().all(|&p| space.is_free(p))
                    };
                    if filled && placed(&fill_glyph, &mut copy) {
                        fills.polygon_add(tint(oxide_nm + if operation.reflect { MIRROR_OXIDE_SHIFT_NM } else { 0.0 }, fade), 0.0, &copy);
                    }
                    if placed(&stroke_glyph, &mut copy) {
                        lines.polyline_add(ink(oxide_nm, fade), STROKE_WIDTH_PT, &copy);
                    }
                }
            }
        }
        fills.fill(painter);
        lines.stroke(painter);
    }
}
