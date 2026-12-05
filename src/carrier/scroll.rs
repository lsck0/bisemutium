use std::f64::consts::{PI, TAU};

use super::{Carrier, Growth, Site, Strand, sample_index};
use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
    shape::{centroid, path_sample, path_walk},
};

const SAMPLES: usize = 240;
const WIDTH_ROOT_PT: f64 = 2.4;
const WIDTH_TIP_PT: f64 = 0.4;
const END_MARGIN_PT: f64 = 12.0;
const WAVE_AMPLITUDE_SHARE: f64 = 0.24;
const HALF_WAVES: (usize, usize) = (3, 6);
const VOLUTE_SAMPLES: usize = 60;
const VOLUTE_TURNS: f64 = 1.2;
const VOLUTE_TIGHTEN: f64 = 0.55;
const VOLUTE_CURL_POWER: f64 = 1.4;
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
    let points = path_walk(from, VOLUTE_SAMPLES, |u| {
        let direction = heading + turn * TAU * VOLUTE_TURNS * u.powf(VOLUTE_CURL_POWER);
        Vec2::from_angle(direction) * (radius_pt * TAU * VOLUTE_TURNS / VOLUTE_SAMPLES as f64 * (1.0 - VOLUTE_TIGHTEN * u))
    });
    let ring_start = (EYE_FROM * VOLUTE_SAMPLES as f64) as usize;
    let eye = centroid(&points[ring_start..]);
    let eye_radius_pt = points[..ring_start].iter().map(|&p| (p - eye).length()).fold(f64::INFINITY, f64::min);
    (points, eye, eye_radius_pt.max(radius_pt * EYE_RADIUS_MIN_SHARE) * EYE_FILL)
}

pub struct Scroll;

pub const CARRIER: &dyn Carrier = &Scroll;

impl Carrier for Scroll {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Vec2, root_radius_pt: f64) -> Growth {
        let height_pt = region.y1_pt - region.y0_pt;
        let middle_y_pt = region.y0_pt + height_pt * 0.5;
        let x_start_pt = root.x + root_radius_pt;
        let x_end_pt = region.x1_pt - END_MARGIN_PT;
        if x_end_pt <= x_start_pt {
            return Growth::default();
        }
        let half_waves = rng.index(HALF_WAVES.0, HALF_WAVES.1 + 1);
        let first_sign = rng.sign();
        let amplitude_pt = height_pt * WAVE_AMPLITUDE_SHARE;
        let points = path_sample(SAMPLES, |t| {
            let x_pt = root.x + (x_end_pt - root.x) * t;
            let ease = ((x_pt - root.x) / root_radius_pt).min(1.0);
            let wave = first_sign * (PI * half_waves as f64 * ((x_pt - x_start_pt) / (x_end_pt - x_start_pt)).max(0.0)).sin();
            Vec2::new(x_pt, root.y + (middle_y_pt - root.y) * ease + wave * amplitude_pt)
        });
        let stem = Strand { points, width_root_pt: WIDTH_ROOT_PT, width_tip_pt: WIDTH_TIP_PT, vigor: 1.0 };
        let span_pt = (x_end_pt - x_start_pt) / half_waves as f64;
        let coil_radius_pt = (span_pt * VOLUTE_RADIUS_SHARE).min(height_pt * VOLUTE_HEIGHT_SHARE);
        let up = Vec2::new(0.0, 1.0);
        let mut strands = Vec::new();
        let mut sites = Vec::new();
        for crest in 0..half_waves {
            let sign = if crest % 2 == 0 { first_sign } else { -first_sign };
            let t = (x_start_pt - root.x + span_pt * (crest as f64 + VOLUTE_LEAVES_AT)) / (x_end_pt - root.x);
            let k = sample_index(&stem, t);
            let shrink = 1.0 - VOLUTE_SHRINK_FALL * crest as f64 / half_waves as f64;
            let (coil, eye, eye_radius_pt) = volute(
                stem.points[k],
                stem.heading(k) - sign * VOLUTE_DEPARTURE_RAD,
                -sign,
                coil_radius_pt * shrink * rng.range_of(VOLUTE_RADIUS_JITTER),
            );
            sites.push(Site { anchor: eye - up * eye_radius_pt, toward: up, stalk_pt: 0.0, share: eye_radius_pt / root_radius_pt });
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
