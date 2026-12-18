use super::{Apollonian, HAIRLINE_PT, Motif, ink, oxide_nm_pick, tint};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
};

const RADIUS_MIN_PT: f64 = 0.7;
const OXIDE_PER_LEVEL_NM: f64 = 22.0;
const FILL_LEVEL_MAX: u32 = 3;
const OXIDE_LEVEL_MAX: u32 = FILL_LEVEL_MAX + 2;
const FADE_POWER: i32 = 3;
const FADE_AT_RIM: f64 = 0.35;

#[derive(Clone, Copy)]
struct Circle {
    curvature: f64,
    center: Vec2,
}

impl Circle {
    fn radius(&self) -> f64 {
        1.0 / self.curvature.abs()
    }
}

fn reflect(a: Circle, b: Circle, c: Circle, d: Circle) -> Circle {
    let curvature = 2.0 * (a.curvature + b.curvature + c.curvature) - d.curvature;
    let weighted = (a.center * a.curvature + b.center * b.curvature + c.center * c.curvature) * 2.0 - d.center * d.curvature;
    Circle { curvature, center: weighted * (1.0 / curvature) }
}

struct Gasket {
    fills: Batch,
    lines: Batch,
    origin: Vec2,
    radius_pt: f64,
    oxide_nm: f64,
}

impl Gasket {
    fn circle_draw(&mut self, circle: Circle, level: u32) {
        let fade = ((circle.center - self.origin).length() / self.radius_pt).powi(FADE_POWER) * FADE_AT_RIM;
        let oxide_nm = self.oxide_nm + OXIDE_PER_LEVEL_NM * f64::from(level.min(OXIDE_LEVEL_MAX));
        if level <= FILL_LEVEL_MAX {
            self.fills.circle_add(tint(oxide_nm, fade), 0.0, circle.center, circle.radius());
        }
        self.lines.circle_add(ink(oxide_nm, fade), HAIRLINE_PT, circle.center, circle.radius());
    }

    fn gap_fill(&mut self, a: Circle, b: Circle, c: Circle, opposite: Circle, level: u32) {
        let e = reflect(a, b, c, opposite);
        if e.radius() < RADIUS_MIN_PT {
            return;
        }
        self.circle_draw(e, level);
        self.gap_fill(a, b, e, c, level + 1);
        self.gap_fill(a, c, e, b, level + 1);
        self.gap_fill(b, c, e, a, level + 1);
    }
}

impl Motif for Apollonian {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let outer = Circle { curvature: -1.0 / radius_pt, center };
        let turn_rad = rng.range(0.0, std::f64::consts::TAU);
        let inner_radius = radius_pt / (1.0 + 2.0 / 3f64.sqrt());
        let inner: [Circle; 3] = std::array::from_fn(|i| Circle {
            curvature: 1.0 / inner_radius,
            center: center + Vec2::from_angle(turn_rad + std::f64::consts::TAU * i as f64 / 3.0) * (radius_pt - inner_radius),
        });
        let mut gasket = Gasket { fills: Batch::default(), lines: Batch::default(), origin: center, radius_pt, oxide_nm: oxide_nm_pick(rng) };
        let rim_oxide_nm = gasket.oxide_nm + OXIDE_PER_LEVEL_NM * f64::from(OXIDE_LEVEL_MAX);
        gasket.lines.circle_add(ink(rim_oxide_nm, 0.0), HAIRLINE_PT, center, radius_pt);
        for c in inner {
            gasket.circle_draw(c, 0);
        }
        let [a, b, c] = inner;
        gasket.gap_fill(a, b, c, outer, 1);
        gasket.gap_fill(outer, a, b, c, 1);
        gasket.gap_fill(outer, a, c, b, 1);
        gasket.gap_fill(outer, b, c, a, 1);
        gasket.fills.fill(painter);
        gasket.lines.stroke(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (4.0, 80.0)
    }
}
