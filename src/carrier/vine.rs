use std::f64::consts::TAU;

use super::{Carrier, Growth, Site, Strand, sample_index, smoothstep};
use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
    shape::path_sample,
};

const SAMPLES: usize = 220;
const WIDTH_ROOT_PT: f64 = 2.8;
const WIDTH_TIP_PT: f64 = 0.3;
const END_MARGIN_PT: f64 = 12.0;
const WAVE_AMPLITUDE_SHARE: f64 = 0.17;
const WAVES: (f64, f64) = (1.3, 2.1);
const WAVE_FALL: f64 = 0.35;
const REST_HEIGHT_SHARE: (f64, f64) = (0.45, 0.65);
const HOOK_FROM: f64 = 0.8;
const HOOK_DROP_SHARE: f64 = 0.55;
const SITES: usize = 6;
const SITE_SPAN_START: f64 = 0.2;
const SITE_SPAN_LENGTH: f64 = 0.78;
const SITE_PLACE_JITTER: f64 = 0.03;
const SITE_SHARE_FIRST: f64 = 0.5;
const SITE_SHARE_FALL: f64 = 0.8;
const STALK_PT: f64 = 3.5;

pub struct Vine;

pub const CARRIER: &dyn Carrier = &Vine;

impl Carrier for Vine {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Vec2, _root_radius_pt: f64) -> Growth {
        let height_pt = region.y1_pt - region.y0_pt;
        let x_end_pt = region.x1_pt - END_MARGIN_PT;
        let waves = rng.range_of(WAVES);
        let phase = rng.range(0.0, TAU);
        let rest_y_pt = region.y0_pt + height_pt * rng.range_of(REST_HEIGHT_SHARE);
        let points = path_sample(SAMPLES, |t| {
            let wave = (TAU * waves * t + phase).sin() * t.sqrt() * (1.0 - WAVE_FALL * t);
            let hook = ((t - HOOK_FROM) / (1.0 - HOOK_FROM)).clamp(0.0, 1.0);
            let x = root.x + (x_end_pt - root.x) * (t - 0.5 * hook * hook * (1.0 - HOOK_FROM));
            let y = root.y + (rest_y_pt - root.y) * smoothstep(t) + wave * height_pt * WAVE_AMPLITUDE_SHARE
                - hook * hook * (rest_y_pt - region.y0_pt) * HOOK_DROP_SHARE;
            Vec2::new(x, y)
        });
        let stem = Strand { points, width_root_pt: WIDTH_ROOT_PT, width_tip_pt: WIDTH_TIP_PT, vigor: 1.0 };
        let sites = (0..SITES)
            .map(|i| {
                let k = sample_index(&stem, SITE_SPAN_START + SITE_SPAN_LENGTH * (i as f64 + 0.5) / SITES as f64 + rng.jitter() * SITE_PLACE_JITTER);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                Site {
                    anchor: stem.points[k],
                    toward: stem.normal(k) * side,
                    stalk_pt: STALK_PT,
                    share: SITE_SHARE_FIRST * SITE_SHARE_FALL.powi(i as i32),
                }
            })
            .collect();
        Growth { strands: vec![stem], sites }
    }
}
