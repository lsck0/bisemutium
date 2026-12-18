use super::{Bismuth, HAIRLINE_PT, Motif, oxide_line};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
};

const TERRACES_MAX: usize = 26;
const SHRINK: (f64, f64) = (0.88, 0.94);
const TWIST_RAD: f64 = 0.035;
const OXIDE_STEP_NM: f64 = 7.0;
const CRYSTALS_PER_PT: f64 = 0.08;
const CRYSTALS_MAX: usize = 6;
const HALF_MIN_PT: f64 = 1.2;
const MAIN_HALF_SHARE: f64 = 0.62;
const SIDE_HALF_SHARE: (f64, f64) = (0.15, 0.35);
const SIDE_OFFSET_SHARE: (f64, f64) = (0.45, 0.75);
/// bismuth's oxide film runs through the low, golden end of the colours, narrower than other motifs' range
const OXIDE_NM: (f64, f64) = (40.0, 200.0);
const STROKE_WIDTH_PT: f64 = HAIRLINE_PT * 1.4;
const DRIFT_SHARE: f64 = 0.4;

impl Motif for Bismuth {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let lattice_rad = rng.range(0.0, std::f64::consts::FRAC_PI_2);
        let mut lines = Batch::default();
        let crystals = ((radius_pt * CRYSTALS_PER_PT) as usize).clamp(1, CRYSTALS_MAX);
        for c in 0..crystals {
            let mut half_pt = radius_pt * if c == 0 { MAIN_HALF_SHARE } else { rng.range_of(SIDE_HALF_SHARE) };
            let mut middle = if c == 0 {
                center
            } else {
                center + Vec2::from_angle(rng.range(0.0, std::f64::consts::TAU)) * (radius_pt * rng.range_of(SIDE_OFFSET_SHARE))
            };
            let mut oxide_nm = rng.range_of(OXIDE_NM);
            let twist = TWIST_RAD * rng.sign();
            let mut angle = lattice_rad;
            for _ in 0..TERRACES_MAX {
                if half_pt < HALF_MIN_PT {
                    break;
                }
                let corners =
                    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| middle + Vec2::new(x * half_pt, y * half_pt).rotate(angle));
                lines.polygon_add(oxide_line(oxide_nm), STROKE_WIDTH_PT, &corners);
                let shrink = rng.range_of(SHRINK);
                middle = middle + Vec2::new(rng.jitter(), rng.jitter()) * (half_pt * (1.0 - shrink) * DRIFT_SHARE);
                half_pt *= shrink;
                angle += twist;
                oxide_nm += OXIDE_STEP_NM;
            }
        }
        lines.stroke(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (5.0, 70.0)
    }
}
