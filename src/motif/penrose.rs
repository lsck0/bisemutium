use super::{HAIRLINE_PT, Motif, Patches, fade_by_clearance, ink, oxide_nm_pick, tint};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
    space::Space,
};

const EDGE_PT: f64 = 26.0;
const FADE_REACH_PT: f64 = 36.0;
const FILL_CHANCE: f64 = 0.42;
const THICK_OXIDE_SHIFT_NM: f64 = 75.0;
const OXIDE_PER_PT_NM: f64 = 0.22;
const FADE_MAX: f64 = 0.8;
const SUN_TRIANGLES: u32 = 10;
const GOLDEN_RATIO_INVERSE: f64 = 1.0 / std::f64::consts::GOLDEN_RATIO;
const PICK_HASH: [f64; 3] = [0.731, 0.377, 43_758.545];

#[derive(Clone, Copy)]
struct Triangle {
    thick: bool,
    a: Vec2,
    b: Vec2,
    c: Vec2,
}

fn deflate(triangles: &[Triangle]) -> Vec<Triangle> {
    let mut out = Vec::with_capacity(triangles.len() * 3);
    for t in triangles {
        if t.thick {
            let q = t.b + (t.a - t.b) * GOLDEN_RATIO_INVERSE;
            let r = t.b + (t.c - t.b) * GOLDEN_RATIO_INVERSE;
            out.push(Triangle { thick: true, a: r, b: t.c, c: t.a });
            out.push(Triangle { thick: true, a: q, b: r, c: t.b });
            out.push(Triangle { thick: false, a: r, b: q, c: t.a });
        } else {
            let p = t.a + (t.b - t.a) * GOLDEN_RATIO_INVERSE;
            out.push(Triangle { thick: false, a: t.c, b: p, c: t.b });
            out.push(Triangle { thick: true, a: p, b: t.c, c: t.a });
        }
    }
    out
}

fn sun(center: Vec2, radius_pt: f64, turn_rad: f64) -> Vec<Triangle> {
    (0..SUN_TRIANGLES)
        .map(|i| {
            let angle = |k: f64| turn_rad + (2.0 * f64::from(i) + k) * std::f64::consts::PI / f64::from(SUN_TRIANGLES);
            let mut b = center + Vec2::from_angle(angle(-1.0)) * radius_pt;
            let mut c = center + Vec2::from_angle(angle(1.0)) * radius_pt;
            if i % 2 == 0 {
                std::mem::swap(&mut b, &mut c);
            }
            Triangle { thick: false, a: center, b, c }
        })
        .collect()
}

pub struct Penrose;

pub const MOTIF: &dyn Motif = &Penrose;

impl Motif for Penrose {
    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let patches = Patches::create(rng, density, space);
        let (width, height) = (space.width_pt(), space.height_pt());
        let center = Vec2::new(rng.range(0.0, width), rng.range(0.0, height));
        let mut triangles = sun(center, 2.0 * width.hypot(height), rng.range(0.0, std::f64::consts::TAU));
        let on_page = |t: &Triangle| {
            let (x0, x1) = (t.a.x.min(t.b.x).min(t.c.x), t.a.x.max(t.b.x).max(t.c.x));
            let (y0, y1) = (t.a.y.min(t.b.y).min(t.c.y), t.a.y.max(t.b.y).max(t.c.y));
            x1 >= 0.0 && y1 >= 0.0 && x0 <= width && y0 <= height
        };
        while (triangles[0].b - triangles[0].c).length() > EDGE_PT {
            triangles = deflate(&triangles);
            triangles.retain(on_page);
        }
        triangles.retain(|t| space.is_free(t.a) && space.is_free(t.b) && space.is_free(t.c) && patches.keeps(t.a));
        let oxide_base_nm = oxide_nm_pick(rng);
        let (mut fills, mut lines) = (Batch::default(), Batch::default());
        for t in &triangles {
            let centroid = (t.a + t.b + t.c) * (1.0 / 3.0);
            let fade = (fade_by_clearance(space, centroid, FADE_REACH_PT) * FADE_MAX).max(patches.fade(t.a));
            let oxide_nm = oxide_base_nm + (t.a.x + t.a.y) * OXIDE_PER_PT_NM + if t.thick { THICK_OXIDE_SHIFT_NM } else { 0.0 };
            let base = (t.b + t.c) * 0.5;
            let pick = ((base.x * PICK_HASH[0] + base.y * PICK_HASH[1]).sin() * PICK_HASH[2]).fract().abs();
            if pick < FILL_CHANCE {
                fills.polygon_add(tint(oxide_nm, fade), 0.0, &[t.a, t.b, t.c]);
            }
            lines.polyline_add(ink(oxide_nm, fade), HAIRLINE_PT, &[t.c, t.a, t.b]);
        }
        fills.fill(painter);
        lines.stroke(painter);
    }
}
