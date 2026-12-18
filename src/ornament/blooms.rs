use std::f64::consts::{PI, TAU};

use super::{Bed, Blooms, GAP_PT, Layers, Ornament, Place, StrandWalkOptions, oxide_pale, strand_walk};
use crate::{
    color::{Rgb, saturated_color},
    geometry::Vec2,
    motif::HAIRLINE_PT,
    rng::Rng,
    shape::{epicycloid, lens, lissajous, maurer_rose, pentagrams, phyllotaxis, polygon, rose, seed_of_life, spirograph, star_polygon, superformula},
};

const WALK: StrandWalkOptions = StrandWalkOptions { every_pt: 22.0, first: (0.3, 1.0), next: (0.6, 1.4) };
const STALK_PT: (f64, f64) = (3.0, 7.0);
const RADIUS_PT: (f64, f64) = (5.0, 8.5);
const ANGLE: (f64, f64) = (0.5, 0.9);
const CROWN_PT: (f64, f64) = (7.0, 11.5);
/// a crown bloom sits this share of its radius out from the crown's anchor
const CROWN_REACH: f64 = 0.55;
/// a meadow's blooms stand wider apart and only on its stronger strands
const MEADOW_WALK: StrandWalkOptions = StrandWalkOptions { every_pt: WALK.every_pt * 2.5, ..WALK };
const MEADOW_VIGOR_MIN: f64 = 0.7;
/// blooms on the weakest strands are this much smaller
const WEAK_SHRINK: f64 = 0.4;
/// a stalk bows sideways by this share of its length
const STALK_SWAY: f64 = 0.25;
const SEPAL_CHANCE: f64 = 0.6;
const SEPAL_SHADE: f64 = 0.3;
const SPECIES: usize = 4;
const SPECIES_HUE_STEP_NM: f64 = 55.0;
const HUE_JITTER_NM: f64 = 10.0;
const HEART_HUE_OFFSET_NM: f64 = 95.0;
const LAYER_HUE_STEP_NM: f64 = 40.0;
const SEPAL_PT: (f64, f64) = (2.5, 4.0);
const SEPAL_ANGLE: (f64, f64) = (0.7, 1.1);
const OUTLINE_WIDTH: f64 = 0.7;
const HEAD_DISC: f64 = 0.45;
/// a bloom's heart, its pale wash behind line forms, and its inner layer, as shares of its radius
const HEART_SHARE: f64 = 0.16;
const WASH_SHARE: f64 = 0.8;
const WASH_FADE: f64 = 0.2;
const INNER_SHARE: f64 = 0.5;
const LINE_DARKEN: f64 = 0.55;
const HEART_DARKEN: f64 = 0.8;
const HEAD_RAYS: u32 = 13;

#[derive(Clone, Copy)]
enum Form {
    Rose(u32, u32),
    Maurer(u32, u32),
    Spirograph(u32, u32, f64),
    Epicycloid(u32),
    Superformula(f64, [f64; 3]),
    Lissajous(u32, u32),
    Head,
    Stars(u32, u32),
    Pentagrams,
    SeedOfLife,
}

const FORMS: [Form; 22] = [
    Form::Rose(5, 1),
    Form::Rose(4, 1),
    Form::Rose(3, 2),
    Form::Rose(7, 3),
    Form::Maurer(2, 39),
    Form::Maurer(4, 31),
    Form::Maurer(6, 71),
    Form::Spirograph(2, 5, 0.9),
    Form::Spirograph(3, 7, 0.75),
    Form::Spirograph(3, 8, 1.0),
    Form::Epicycloid(5),
    Form::Epicycloid(6),
    Form::Superformula(6.0, [1.0, 1.0, 8.0]),
    Form::Superformula(5.0, [2.0, 7.0, 7.0]),
    Form::Superformula(8.0, [0.6, 1.0, 1.0]),
    Form::Lissajous(4, 3),
    Form::Lissajous(5, 4),
    Form::Head,
    Form::Stars(7, 3),
    Form::Stars(8, 3),
    Form::Pentagrams,
    Form::SeedOfLife,
];

struct Species {
    form: Form,
    hue_nm: f64,
}

struct Paint {
    petal: Rgb,
    line: Rgb,
    heart: Rgb,
}

impl Paint {
    fn of(hue_nm: f64) -> Self {
        Self {
            petal: saturated_color(hue_nm),
            line: saturated_color(hue_nm).scale(LINE_DARKEN),
            heart: saturated_color(hue_nm + HEART_HUE_OFFSET_NM).scale(HEART_DARKEN),
        }
    }
}

fn filled(layers: &mut Layers, paint: &Paint, outline: &[Vec2]) {
    layers.accents.polygon_add(paint.petal, 0.0, outline);
    layers.overlines.polygon_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, outline);
}

fn bloom_add(layers: &mut Layers, rng: &mut Rng, species: &[Species], center: Vec2, radius_pt: f64) {
    let species = &species[rng.index(0, species.len())];
    let hue_nm = species.hue_nm + rng.jitter() * HUE_JITTER_NM;
    let paint = Paint::of(hue_nm);
    let turn = rng.range(0.0, TAU);
    let heart_pt = radius_pt * HEART_SHARE;
    let wash = oxide_pale(hue_nm, WASH_FADE);
    match species.form {
        Form::Rose(n, d) => {
            layers.accents_outlined.outlined_add(paint.petal, paint.line, HAIRLINE_PT * OUTLINE_WIDTH, &rose(center, radius_pt, n, d, turn));
            layers.accents.circle_add(paint.heart, 0.0, center, heart_pt);
        }
        Form::Maurer(n, step_deg) => {
            let petals = rose(center, radius_pt, n, 1, turn);
            layers.accents_outlined.outlined_add(oxide_pale(hue_nm, 0.1), paint.line, HAIRLINE_PT * OUTLINE_WIDTH, &petals);
            layers.overlines.polyline_add(paint.heart, HAIRLINE_PT * 0.2, &maurer_rose(center, radius_pt, n, step_deg, turn));
        }
        Form::Spirograph(p, q, pen) => {
            layers.accents.circle_add(wash, 0.0, center, radius_pt * WASH_SHARE);
            layers.overlines.polygon_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, &spirograph(center, radius_pt, p, q, pen, turn));
            layers.accents.circle_add(paint.heart, 0.0, center, heart_pt);
        }
        Form::Epicycloid(cusps) => {
            filled(layers, &paint, &epicycloid(center, radius_pt, cusps, turn));
            filled(layers, &Paint::of(hue_nm + LAYER_HUE_STEP_NM), &epicycloid(center, radius_pt * INNER_SHARE, cusps, turn + PI / f64::from(cusps)));
            layers.accents.circle_add(paint.heart, 0.0, center, heart_pt);
        }
        Form::Superformula(m, n) => {
            filled(layers, &paint, &superformula(center, radius_pt, m, n, turn));
            filled(layers, &Paint::of(hue_nm + LAYER_HUE_STEP_NM), &superformula(center, radius_pt * INNER_SHARE, m, n, turn + PI / m));
            layers.accents.circle_add(paint.heart, 0.0, center, heart_pt);
        }
        Form::Lissajous(a, b) => {
            layers.accents.circle_add(wash, 0.0, center, radius_pt * WASH_SHARE);
            layers.overlines.polyline_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, &lissajous(center, radius_pt, a, b, turn));
            layers.accents.circle_add(paint.heart, 0.0, center, heart_pt);
        }
        Form::Head => {
            for k in 0..HEAD_RAYS {
                let heading = turn + TAU * f64::from(k) / f64::from(HEAD_RAYS);
                let base = center + Vec2::from_angle(heading) * (radius_pt * HEAD_DISC);
                filled(layers, &paint, &lens(base, heading, radius_pt * (1.0 - HEAD_DISC), 0.45, 5));
            }
            let disc = Paint::of(hue_nm + HEART_HUE_OFFSET_NM);
            layers.accents.circle_add(disc.line, 0.0, center, radius_pt * HEAD_DISC * 1.08);
            for (k, (at, r)) in phyllotaxis(center, radius_pt * HEAD_DISC, 34).into_iter().enumerate() {
                let color = if k.is_multiple_of(2) { disc.line } else { disc.petal };
                layers.accents.circle_add(color, 0.0, at, r);
            }
        }
        Form::Stars(n, k) => {
            filled(layers, &paint, &star_polygon(center, radius_pt, n, k, turn));
            filled(layers, &Paint::of(hue_nm + HEART_HUE_OFFSET_NM), &star_polygon(center, radius_pt * INNER_SHARE, n, k, turn + PI / f64::from(n)));
        }
        Form::Pentagrams => {
            for (level, pentagon) in pentagrams(center, radius_pt, 3, turn).iter().enumerate() {
                let paint = Paint::of(hue_nm + LAYER_HUE_STEP_NM * level as f64);
                let star: Vec<Vec2> = (0..pentagon.len()).map(|i| pentagon[i * 2 % pentagon.len()]).collect();
                if level == 0 {
                    layers.accents.polygon_add(wash, 0.0, pentagon);
                    layers.overlines.polygon_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, pentagon);
                }
                filled(layers, &paint, &star);
            }
        }
        Form::SeedOfLife => {
            let circle_pt = radius_pt * 0.5;
            let petals = 6;
            layers.accents.circle_add(wash, 0.0, center, radius_pt);
            for at in seed_of_life(center, radius_pt, turn) {
                layers.overlines.circle_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, at, circle_pt);
            }
            layers.overlines.circle_add(paint.line, HAIRLINE_PT * OUTLINE_WIDTH, center, radius_pt);
            for tip in polygon(center, circle_pt, petals, turn + PI / f64::from(petals)) {
                layers.accents.circle_add(paint.heart, 0.0, tip, heart_pt * 0.5);
            }
        }
    }
}

/// The few species a recipe's blooms come in, picked by its palette and not by the page, so every page of a document
/// shows the same garden.
fn species_pick(bed: &Bed) -> Vec<Species> {
    let mut rng = Rng::new(bed.palette.accent_nm.to_bits()).fork("species");
    let mut forms = FORMS.to_vec();
    (0..SPECIES)
        .map(|i| {
            let form = forms.swap_remove(rng.index(0, forms.len()));
            Species { form, hue_nm: bed.palette.accent_nm + SPECIES_HUE_STEP_NM * i as f64 }
        })
        .collect()
}

impl Ornament for Blooms {
    fn grow(&self, bed: &Bed, rng: &mut Rng, layers: &mut Layers) {
        let species = species_pick(bed);
        for crown in bed.crowns {
            let radius_pt = rng.range_of(CROWN_PT);
            let center = crown.anchor + crown.toward * (radius_pt * CROWN_REACH);
            if bed.space.clearance(center) >= radius_pt && layers.claim(center, radius_pt) {
                layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[crown.anchor, center]);
                bloom_add(layers, rng, &species, center, radius_pt);
            }
        }
        let (walk, vigor_min) = if bed.place == Place::Meadow { (MEADOW_WALK, MEADOW_VIGOR_MIN) } else { (WALK, 0.0) };
        for strand in bed.growth.strands.iter().filter(|s| s.vigor >= vigor_min) {
            strand_walk(strand, rng, walk, |rng, k| {
                let side = rng.sign();
                let radius_pt = rng.range_of(RADIUS_PT) * (1.0 - WEAK_SHRINK * (1.0 - strand.vigor));
                let stalk_pt = rng.range_of(STALK_PT);
                let direction = Vec2::from_angle(strand.heading(k) + side * rng.range_of(ANGLE));
                let center = strand.points[k] + direction * (stalk_pt + radius_pt);
                let free = bed.space.is_free(strand.points[k]) && bed.space.clearance(center) >= radius_pt;
                if !free || !layers.claim(center, radius_pt + GAP_PT) {
                    return true;
                }
                let sway = direction.perpendicular() * (stalk_pt * STALK_SWAY * side);
                let middle = strand.points[k] + direction * (stalk_pt * 0.5) + sway;
                layers.lines.polyline_add(bed.palette.stem, HAIRLINE_PT, &[strand.points[k], middle, center]);
                if rng.chance(SEPAL_CHANCE) {
                    let heading = direction.y.atan2(direction.x) - side * rng.range_of(SEPAL_ANGLE);
                    layers.leaf_add(bed.palette, middle, heading, rng.range_of(SEPAL_PT), SEPAL_SHADE);
                }
                bloom_add(layers, rng, &species, center, radius_pt);
                true
            });
        }
    }
}
