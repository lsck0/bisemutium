use super::{Carrier, Garland, Growth, Root, Site, SiteShares, Strand};
use crate::{
    geometry::{Rect, Vec2},
    rng::Rng,
};

const SAMPLES_PER_SWAG: usize = 48;
const WIDTH_ROOT_PT: f64 = 1.8;
const WIDTH_TIP_PT: f64 = 0.6;
const END_MARGIN_PT: f64 = 14.0;
const NAIL_DROP_PT: f64 = 10.0;
const SWAGS: (usize, usize) = (3, 5);
const SAG_SHARE: (f64, f64) = (0.3, 0.45);
const SAG_FALL: f64 = 0.25;
const FIRST_NAIL_SHARE: f64 = 0.7;
const VIGOR: f64 = 0.8;
const STALK_PT: f64 = 4.0;
const SITE_SHARES: SiteShares = SiteShares { first: 0.5, fall: 0.85 };

impl Carrier for Garland {
    fn grow(&self, rng: &mut Rng, region: Rect, root: Root) -> Growth {
        let height_pt = region.height_pt();
        let nail_y_pt = region.y1_pt - NAIL_DROP_PT;
        let swags = rng.index_of(SWAGS);
        let x0 = root.center.x + root.radius_pt * FIRST_NAIL_SHARE;
        let x1 = region.x1_pt - END_MARGIN_PT;
        if x1 <= x0 {
            return Growth::default();
        }
        let nails: Vec<Vec2> = (0..=swags).map(|i| Vec2::new(x0 + (x1 - x0) * i as f64 / swags as f64, nail_y_pt)).collect();
        let mut points = Vec::with_capacity(swags * SAMPLES_PER_SWAG + 1);
        let mut sites = Vec::with_capacity(swags);
        for (i, pair) in nails.windows(2).enumerate() {
            let (from, to) = (pair[0], pair[1]);
            let sag_pt = height_pt * rng.range_of(SAG_SHARE) * (1.0 - SAG_FALL * i as f64 / swags as f64);
            let mut lowest = from;
            for k in 0..SAMPLES_PER_SWAG {
                let t = k as f64 / SAMPLES_PER_SWAG as f64;
                let p = from + (to - from) * t - Vec2::new(0.0, sag_pt * 4.0 * t * (1.0 - t));
                if p.y < lowest.y {
                    lowest = p;
                }
                points.push(p);
            }
            sites.push(Site { anchor: lowest, toward: Vec2::new(0.0, -1.0), stalk_pt: STALK_PT, share: SITE_SHARES.get(i) });
        }
        points.push(nails[swags]);
        Growth { strands: vec![Strand { points, width_root_pt: WIDTH_ROOT_PT, width_tip_pt: WIDTH_TIP_PT, vigor: VIGOR }], sites }
    }
}
