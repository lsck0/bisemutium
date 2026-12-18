use std::f64::consts::TAU;

use crate::{
    carrier::{Growth, Root, Site, Strand},
    color::{Rgb, saturated_color},
    geometry::{Rect, Vec2},
    motif::{HAIRLINE_PT, PAPER, ink, tint},
    pdf::{Batch, Painter},
    recipe::Palette,
    rng::Rng,
    shape::{lens, serrate},
    space::Space,
};

include!(concat!(env!("OUT_DIR"), "/ornament.rs"));

pub const GAP_PT: f64 = 1.5;
/// figures may overlap this share of the smaller one's radius, so they nestle instead of keeping a gap
const CLAIM_OVERLAP: f64 = 0.3;
const LEAF_WIDTH: f64 = 0.36;
/// fine double serrations from this length on, single coarse ones below
const LEAF_SERRATION: [(f64, u32, f64); 2] = [(10.0, 2, 0.55), (0.0, 1, 1.0)];
const LEAF_HUE_SHIFT_NM: f64 = 14.0;
const LEAF_VEIN_MIN_PT: f64 = 6.0;
const LEAF_VEIN_PAIRS: u32 = 3;
const LEAF_VEIN_ANGLE_RAD: f64 = 0.7;
const SPROUT_STRAND_MIN_PT: f64 = 8.0;
/// sprouts start within this share of their spacing from a strand's root, and keep this share of it between them
const SPROUT_FIRST: (f64, f64) = (0.5, 1.0);
const SPROUT_NEXT: (f64, f64) = (0.7, 1.3);
/// a sprout at the tip is this much shorter than one at the root
const SPROUT_TIP_SHORTEN: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Place {
    Banner = 1,
    Sprig = 2,
    Meadow = 3,
    Divider = 4,
}

impl Place {
    pub const ALL: [Self; 4] = [Self::Banner, Self::Sprig, Self::Meadow, Self::Divider];
    /// every place with room for a figure, which a sprig has not
    pub const ROOMY: [Self; 3] = [Self::Banner, Self::Meadow, Self::Divider];
}

pub struct Bed<'a> {
    pub place: Place,
    pub space: &'a Space,
    pub region: Rect,
    pub growth: &'a Growth,
    pub crowns: &'a [Site],
    pub root: Root,
    pub palette: &'a Palette,
}

#[derive(Default)]
pub struct Layers {
    pub wood: Batch,
    pub foliage: Batch,
    /// foliage with its outline, painted between foliage and lines
    pub foliage_outlined: Batch,
    pub lines: Batch,
    pub accents: Batch,
    /// accents with their outline, painted between accents and overlines
    pub accents_outlined: Batch,
    pub overlines: Batch,
    claims: Vec<(Vec2, f64)>,
}

pub struct Sprout {
    pub base: Vec2,
    pub heading: f64,
    pub length_pt: f64,
    pub shade: f64,
}

/// The first stop comes after `first` times `every_pt`, each next `next` times it further.
#[derive(Clone, Copy)]
pub struct StrandWalkOptions {
    pub every_pt: f64,
    pub first: (f64, f64),
    pub next: (f64, f64),
}

#[derive(Clone, Copy)]
pub struct SproutsOptions {
    pub every_pt: f64,
    pub length_pt: (f64, f64),
    pub angle_rad: (f64, f64),
}

/// Tries `tries` times to place a figure on a random strand of at least `points_min` points, until `count_max` stand.
#[derive(Clone, Copy)]
pub struct FiguresPlaceOptions {
    pub points_min: usize,
    pub tries: usize,
    pub count_max: usize,
}

pub trait Ornament: Sync {
    /// where it grows, everywhere unless it says otherwise
    fn places(&self) -> &'static [Place] {
        &Place::ALL
    }

    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers);
}

pub fn all_free<'a, Points>(space: &Space, points: Points) -> bool
where
    Points: IntoIterator<Item = &'a Vec2>,
{
    points.into_iter().all(|&p| space.is_free(p))
}

pub fn strand_vigor_scale(strand: &Strand) -> f64 {
    0.5 + 0.5 * strand.vigor
}

pub fn strand_near(strand: &Strand, rng: &mut Rng, reach_pt: (f64, f64)) -> Vec2 {
    let near = strand.points[rng.index(0, strand.last() + 1)];
    near + Vec2::from_angle(rng.range(0.0, TAU)) * rng.range_of(reach_pt)
}

pub fn leaf_hue_nm(palette: &Palette, shade: f64) -> f64 {
    palette.leaf_nm + shade * LEAF_HUE_SHIFT_NM
}

pub fn oxide_pale(hue_nm: f64, pale: f64) -> Rgb {
    saturated_color(hue_nm).mix(PAPER, pale)
}

impl Layers {
    pub fn paint(mut self, painter: &mut Painter) {
        self.wood.fill(painter);
        self.foliage.fill(painter);
        self.foliage_outlined.fill(painter);
        self.lines.stroke(painter);
        self.accents.fill(painter);
        self.accents_outlined.fill(painter);
        self.overlines.stroke(painter);
    }

    pub fn is_available(&self, center: Vec2, radius_pt: f64) -> bool {
        !self.claims.iter().any(|&(claimed, r)| (claimed - center).length() < r + radius_pt - CLAIM_OVERLAP * r.min(radius_pt))
    }

    pub fn claim(&mut self, center: Vec2, radius_pt: f64) -> bool {
        let available = self.is_available(center, radius_pt);
        if available {
            self.claims.push((center, radius_pt));
        }
        available
    }

    pub fn claim_free<'a, Points>(&mut self, space: &Space, points: Points, center: Vec2, radius_pt: f64) -> bool
    where
        Points: IntoIterator<Item = &'a Vec2>,
    {
        all_free(space, points) && self.claim(center, radius_pt)
    }

    pub fn claim_clear(&mut self, space: &Space, center: Vec2, radius_pt: f64) -> bool {
        space.clearance(center) >= radius_pt + GAP_PT && self.claim(center, radius_pt + GAP_PT)
    }

    pub fn leaf_add(&mut self, palette: &Palette, base: Vec2, heading: f64, length_pt: f64, shade: f64) {
        let blade = leaf_blade(base, heading, length_pt);
        let hue_nm = leaf_hue_nm(palette, shade);
        self.foliage_outlined.outlined_add(tint(hue_nm, shade * 0.05), ink(palette.leaf_nm, 0.15), HAIRLINE_PT * 0.7, &blade);
        let vein = tint(hue_nm, 0.45);
        let along = Vec2::from_angle(heading);
        self.lines.polyline_add(vein, HAIRLINE_PT * 0.6, &[base, base + along * (length_pt * 0.85)]);
        if length_pt < LEAF_VEIN_MIN_PT {
            return;
        }
        for pair in 1..=LEAF_VEIN_PAIRS {
            let t = f64::from(pair) / f64::from(LEAF_VEIN_PAIRS + 1);
            let from = base + along * (length_pt * t);
            let reach_pt = length_pt * LEAF_WIDTH * 0.5 * (1.0 - (2.0 * t - 1.0).powi(2)) * 0.8;
            for side in [-1.0, 1.0] {
                let to = from + Vec2::from_angle(heading + side * LEAF_VEIN_ANGLE_RAD) * reach_pt;
                self.lines.polyline_add(vein, HAIRLINE_PT * 0.45, &[from, to]);
            }
        }
    }
}

/// the outline `Layers::leaf_add` fills: a lens with Koch serrations, finer on a longer leaf
pub fn leaf_blade(base: Vec2, heading: f64, length_pt: f64) -> Vec<Vec2> {
    serrate(lens(base, heading, length_pt, LEAF_WIDTH, 3), length_pt, &LEAF_SERRATION)
}

impl Sprout {
    pub fn along(&self, share: f64) -> Vec2 {
        self.base + Vec2::from_angle(self.heading) * (self.length_pt * share)
    }
}

/// Walks a strand and offers `stop` the samples about `every_pt` apart, counted from the last one it took. A sample
/// `stop` refuses, by returning false, leaves the next one to be offered.
pub fn strand_walk<Stop>(strand: &Strand, rng: &mut Rng, options: StrandWalkOptions, mut stop: Stop)
where
    Stop: FnMut(&mut Rng, usize) -> bool,
{
    let mut walked_pt = 0.0;
    let mut next_pt = options.every_pt * rng.range_of(options.first);
    for k in 1..=strand.last() {
        walked_pt += (strand.points[k] - strand.points[k - 1]).length();
        if walked_pt >= next_pt && stop(rng, k) {
            next_pt = walked_pt + options.every_pt * rng.range_of(options.next);
        }
    }
}

/// short shoots off every strand, alternating sides, shorter toward the tip, where the space is free
pub fn sprouts(bed: &Bed, rng: &mut Rng, options: SproutsOptions) -> Vec<Sprout> {
    let mut sprouts = Vec::new();
    for strand in bed.growth.strands.iter().filter(|s| s.length_pt() >= SPROUT_STRAND_MIN_PT) {
        let scale = strand_vigor_scale(strand);
        let mut side = rng.sign();
        let walk = StrandWalkOptions { every_pt: options.every_pt * scale, first: SPROUT_FIRST, next: SPROUT_NEXT };
        strand_walk(strand, rng, walk, |rng, k| {
            if !bed.space.is_free(strand.points[k]) {
                return false;
            }
            side = -side;
            let shade = k as f64 / strand.last() as f64;
            sprouts.push(Sprout {
                base: strand.points[k],
                heading: strand.heading(k) + side * rng.range_of(options.angle_rad),
                length_pt: rng.range_of(options.length_pt) * scale * (1.0 - SPROUT_TIP_SHORTEN * shade),
                shade,
            });
            true
        });
    }
    sprouts
}

pub fn figures_place<Figure>(strands: &[Strand], rng: &mut Rng, options: FiguresPlaceOptions, mut place: Figure)
where
    Figure: FnMut(&mut Rng, &Strand) -> bool,
{
    let strands: Vec<&Strand> = strands.iter().filter(|s| s.points.len() >= options.points_min).collect();
    if strands.is_empty() {
        return;
    }
    let mut count = 0;
    for _ in 0..options.tries {
        if count == options.count_max {
            break;
        }
        let strand = strands[rng.index(0, strands.len())];
        if place(rng, strand) {
            count += 1;
        }
    }
}
