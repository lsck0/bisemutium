use std::f64::consts::TAU;

use super::{Carrier, Growth, Site, Strand, sample_index, smoothstep};
use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
    shape::{path_sample, path_walk},
};

const SAMPLES: usize = 200;
const SHOOT_SAMPLES: usize = 30;
const WIDTH_ROOT_PT: f64 = 3.0;
const WIDTH_TIP_PT: f64 = 0.4;
const END_MARGIN_PT: f64 = 16.0;
const WAVE_AMPLITUDE_SHARE: f64 = 0.08;
const WAVES: f64 = 1.5;
const REST_HEIGHT_SHARE: (f64, f64) = (0.4, 0.55);
const SHOOTS: (usize, usize) = (4, 6);
const SHOOT_ANGLE_RAD: (f64, f64) = (0.6, 0.95);
const SHOOT_ANGLE_KEPT: f64 = 0.3;
const SHOOT_LENGTH_SHARE: (f64, f64) = (0.3, 0.45);
const SHOOT_LENGTH_FALL: f64 = 0.35;
const SHOOT_SPAN_START: f64 = 0.15;
const SHOOT_SPAN_LENGTH: f64 = 0.75;
const SHOOT_PLACE_JITTER: f64 = 0.03;
const SHOOT_WIDTH_SHARE: f64 = 0.55;
const SHOOT_VIGOR: f64 = 0.6;
const STALK_PT: f64 = 1.0;
const SITE_SHARE_FIRST: f64 = 0.45;
const SITE_SHARE_FALL: f64 = 0.85;

pub struct Branch;

pub const CARRIER: &dyn Carrier = &Branch;

impl Carrier for Branch {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Vec2, _root_radius_pt: f64) -> Growth {
        let height_pt = region.y1_pt - region.y0_pt;
        let x_end_pt = region.x1_pt - END_MARGIN_PT;
        let rest_y_pt = region.y0_pt + height_pt * rng.range_of(REST_HEIGHT_SHARE);
        let phase = rng.range(0.0, TAU);
        let points = path_sample(SAMPLES, |t| {
            let wave = (TAU * WAVES * t + phase).sin() * t.sqrt();
            Vec2::new(root.x + (x_end_pt - root.x) * t, root.y + (rest_y_pt - root.y) * smoothstep(t) + wave * height_pt * WAVE_AMPLITUDE_SHARE)
        });
        let stem = Strand { points, width_root_pt: WIDTH_ROOT_PT, width_tip_pt: WIDTH_TIP_PT, vigor: 1.0 };
        let shoots = rng.index(SHOOTS.0, SHOOTS.1 + 1);
        let side_first = rng.sign();
        let mut strands = Vec::with_capacity(shoots + 1);
        let mut sites = Vec::with_capacity(shoots + 1);
        for i in 0..shoots {
            let t = SHOOT_SPAN_START + SHOOT_SPAN_LENGTH * (i as f64 + 0.5) / shoots as f64 + rng.jitter() * SHOOT_PLACE_JITTER;
            let k = sample_index(&stem, t);
            let side = if i % 2 == 0 { side_first } else { -side_first };
            let departure_rad = rng.range_of(SHOOT_ANGLE_RAD) * side;
            let length_pt = height_pt * rng.range_of(SHOOT_LENGTH_SHARE) * (1.0 - SHOOT_LENGTH_FALL * t);
            let base_heading = stem.heading(k);
            let heading = |u: f64| base_heading + departure_rad * (1.0 - (1.0 - SHOOT_ANGLE_KEPT) * u);
            let shoot = path_walk(stem.points[k], SHOOT_SAMPLES, |u| Vec2::from_angle(heading(u)) * (length_pt / SHOOT_SAMPLES as f64));
            sites.push(Site {
                anchor: shoot[SHOOT_SAMPLES],
                toward: Vec2::from_angle(heading(1.0)),
                stalk_pt: STALK_PT,
                share: SITE_SHARE_FIRST * SITE_SHARE_FALL.powi(i as i32),
            });
            strands.push(Strand {
                points: shoot,
                width_root_pt: stem.width_pt(k) * SHOOT_WIDTH_SHARE,
                width_tip_pt: WIDTH_TIP_PT,
                vigor: SHOOT_VIGOR,
            });
        }
        sites.push(stem.tip_site(STALK_PT, SITE_SHARE_FIRST * SITE_SHARE_FALL.powi(shoots as i32)));
        strands.insert(0, stem);
        Growth { strands, sites }
    }
}
