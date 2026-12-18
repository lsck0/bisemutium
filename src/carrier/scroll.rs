use std::f64::consts::PI;

use super::{Carrier, Growth, Root, Scroll, Site, Strand};
use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
    shape::{Spiral, centroid, path_sample, spiral},
};

const SAMPLES: usize = 240;
const WIDTH_ROOT_PT: f64 = 2.4;
const WIDTH_TIP_PT: f64 = 0.4;
const END_MARGIN_PT: f64 = 12.0;
const WAVE_AMPLITUDE_SHARE: f64 = 0.24;
const HALF_WAVES: (usize, usize) = (3, 6);
const VOLUTE_SAMPLES: usize = 60;
const VOLUTE_TURNS: f64 = 1.2;
const VOLUTE: Spiral = Spiral { samples: VOLUTE_SAMPLES, curl_power: 1.4, tighten: 0.55 };
const VOLUTE_DEPARTURE_RAD: f64 = 0.35;
const VOLUTE_RADIUS_JITTER: (f64, f64) = (0.9, 1.1);
const VOLUTE_SHRINK_FALL: f64 = 0.45;
const VOLUTE_LEAVES_AT: f64 = 0.62;
const VOLUTE_RADIUS_SHARE: f64 = 0.32;
const VOLUTE_HEIGHT_SHARE: f64 = 0.22;
const VOLUTE_WIDTH_ROOT_PT: f64 = 1.4;
const VOLUTE_WIDTH_TIP_PT: f64 = 0.3;
const VOLUTE_VIGOR: f64 = 0.6;
const EYE_FROM: f64 = 0.55;
const EYE_FILL: f64 = 0.8;
const EYE_RADIUS_MIN_SHARE: f64 = 0.25;

fn volute(from: Vec2, heading: f64, turn: f64, radius_pt: f64) -> (Vec<Vec2>, Vec2, f64) {
    let points = spiral(from, heading, turn, radius_pt, VOLUTE_TURNS, VOLUTE);
    let ring_start = (EYE_FROM * VOLUTE_SAMPLES as f64) as usize;
    let eye = centroid(&points[ring_start..]);
    let eye_radius_pt = points[..ring_start].iter().map(|&p| (p - eye).length()).fold(f64::INFINITY, f64::min);
    (points, eye, eye_radius_pt.max(radius_pt * EYE_RADIUS_MIN_SHARE) * EYE_FILL)
}

impl Carrier for Scroll {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Root) -> Growth {
        let Root { center: root_center, radius_pt: root_radius_pt, site_scale_pt } = root;
        let height_pt = region.height_pt();
        let middle_y_pt = region.y0_pt + height_pt * 0.5;
        let x_start_pt = root_center.x + root_radius_pt;
        let x_end_pt = region.x1_pt - END_MARGIN_PT;
        if x_end_pt <= x_start_pt {
            return Growth::default();
        }
        let half_waves = rng.index_of(HALF_WAVES);
        let first_sign = rng.sign();
        let amplitude_pt = height_pt * WAVE_AMPLITUDE_SHARE;
        let points = path_sample(SAMPLES, |t| {
            let x_pt = root_center.x + (x_end_pt - root_center.x) * t;
            let ease = if root_radius_pt > 0.0 { ((x_pt - root_center.x) / root_radius_pt).min(1.0) } else { 1.0 };
            let wave = first_sign * (PI * half_waves as f64 * ((x_pt - x_start_pt) / (x_end_pt - x_start_pt)).max(0.0)).sin();
            Vec2::new(x_pt, root_center.y + (middle_y_pt - root_center.y) * ease + wave * amplitude_pt)
        });
        let stem = Strand { points, width_root_pt: WIDTH_ROOT_PT, width_tip_pt: WIDTH_TIP_PT, vigor: 1.0 };
        let span_pt = (x_end_pt - x_start_pt) / half_waves as f64;
        let coil_radius_pt = (span_pt * VOLUTE_RADIUS_SHARE).min(height_pt * VOLUTE_HEIGHT_SHARE);
        let up = Vec2::new(0.0, 1.0);
        let mut strands = Vec::with_capacity(half_waves + 1);
        let mut sites = Vec::with_capacity(half_waves);
        for crest in 0..half_waves {
            let sign = if crest % 2 == 0 { first_sign } else { -first_sign };
            let t = (x_start_pt - root_center.x + span_pt * (crest as f64 + VOLUTE_LEAVES_AT)) / (x_end_pt - root_center.x);
            let k = stem.sample_index(t);
            let shrink = 1.0 - VOLUTE_SHRINK_FALL * crest as f64 / half_waves as f64;
            let (coil, eye, eye_radius_pt) = volute(
                stem.points[k],
                stem.heading(k) - sign * VOLUTE_DEPARTURE_RAD,
                -sign,
                coil_radius_pt * shrink * rng.range_of(VOLUTE_RADIUS_JITTER),
            );
            sites.push(Site { anchor: eye - up * eye_radius_pt, toward: up, stalk_pt: 0.0, share: eye_radius_pt / site_scale_pt });
            strands.push(Strand {
                points: coil,
                width_root_pt: VOLUTE_WIDTH_ROOT_PT * shrink,
                width_tip_pt: VOLUTE_WIDTH_TIP_PT,
                vigor: VOLUTE_VIGOR,
            });
        }
        strands.insert(0, stem);
        Growth { strands, sites }
    }
}
