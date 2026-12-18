use std::f64::consts::{PI, TAU};

use crate::{
    carrier::{Growth, Root, Site, Strand},
    color::saturated_nm,
    geometry::{Rect, Vec2},
    motif::{HAIRLINE_PT, Motif, ink, spots_pack, tint},
    ornament::{Bed, GAP_PT, Layers, Place},
    pdf::Painter,
    recipe::{Entry, Palette, Recipe},
    rng::Rng,
    shape::{curl, path_sample, path_walk, pebbles, ribbon},
    space::Space,
};

const FOCAL_SEARCH_SHARE: f64 = 0.3;
const FOCAL_SEARCH_STEP_PT: f64 = 2.0;
const FOCAL_RADIUS_MAX_PT: f64 = 44.0;
const FOCAL_RADIUS_MIN_PT: f64 = 8.0;
const SITE_RADIUS_MIN_PT: f64 = 3.5;
const SITE_SHRINK: f64 = 0.8;
const STALK_WIDTH: f64 = 1.6;
const STALK_BEND: f64 = 0.4;
const SPRIG_LENGTH_PT: (f64, f64) = (17.0, 72.0);
const SPRIG_REACH_STEP_PT: f64 = 2.0;
const SPRIG_BAND_PT: f64 = 6.0;
const SPRIG_SAG_PT: f64 = 3.0;
const SPRIG_WAVE_PT: f64 = 2.5;
const SPRIG_WAVE_SHARE: (f64, f64) = (0.5, 1.0);
const SPRIG_SAMPLES: usize = 48;
const SPRIG_VIGOR: f64 = 0.55;
const SPRIG_REGION_PAD_PT: f64 = 10.0;
const STRAND_WIDTH_SHARE: f64 = 0.65;
const SPRIG_WIDTH_PT: (f64, f64) = (0.35, 1.05);
const SPRIG_JOIN_RAD: f64 = 0.55;
const SPRIG_CURL_OFFSET_RAD: f64 = 0.4;
const SPRIG_CURL_RADIUS_PT: f64 = 2.0;
const SPRIG_CURL_TURNS: f64 = 1.2;
const SPRIG_LEAVES: [(f64, f64); 2] = [(0.35, -1.0), (0.62, 1.0)];
const SPRIG_LEAF_ANGLE_RAD: f64 = 0.75;
const SPRIG_LEAF_PT: (f64, f64) = (4.5, 6.0);
const MEADOW_HILL_SPACING_PT: f64 = 150.0;
const MEADOW_HILL_HALF_WIDTH_PT: (f64, f64) = (45.0, 100.0);
const MEADOW_HILL_HEIGHT_PT: (f64, f64) = (14.0, 28.0);
const MEADOW_PEBBLE_PT: f64 = 5.0;
const MEADOW_BED_PT: f64 = 12.0;
const MEADOW_BED_HALF_WIDTH_SHARE: f64 = 0.55;
const MEADOW_PEBBLE_FADE: (f64, f64) = (0.08, 0.4);
const MEADOW_PEBBLE_HUE_OFFSET_NM: f64 = 60.0;
const MEADOW_PEBBLE_HUE_JITTER_NM: f64 = 30.0;
const MEADOW_PEBBLE_RIM_FADE: f64 = 0.3;
const MEADOW_PEBBLE_RIM_FADE_PER_DEPTH: f64 = 0.3;
const MEADOW_PEBBLE_RIM_WIDTH: f64 = 0.6;
const MEADOW_PLANT_SPACING_PT: (f64, f64) = (34.0, 78.0);
const MEADOW_EDGE_PT: f64 = 12.0;
const MEADOW_ROOT_SINK_PT: f64 = 1.0;
const MEADOW_HEADROOM_PT: f64 = 22.0;
const MEADOW_STEM_SAMPLES: usize = 40;
const MEADOW_STEM_WIDTH_PT: (f64, f64) = (1.6, 0.65);
const MEADOW_STEM_VIGOR: (f64, f64) = (0.7, 1.0);
const MEADOW_LEAN_RAD: f64 = 0.3;
const MEADOW_BEND_RAD: f64 = 0.7;
const MEADOW_SWAY_RAD: f64 = 0.15;
const MEADOW_SHOOT_ANGLE_RAD: (f64, f64) = (0.5, 0.95);
const MEADOW_SHOOT_TURN_UP_RAD: (f64, f64) = (0.3, 0.7);
const MEADOW_SHOOT_WIDTH_SHARE: f64 = 0.7;
const MEADOW_SHOOT_TIP_WIDTH_PT: f64 = 0.5;
const MEADOW_SHOOT_VIGOR: f64 = 0.5;
const MEADOW_STRAND_MIN_PT: f64 = 12.0;
const MEADOW_STRUCTURE_EVERY: usize = 3;
const MEADOW_STRUCTURE_RADIUS_PT: f64 = 15.0;
const GRASS_SPACING_PT: (f64, f64) = (7.0, 16.0);
const GRASS_BLADES: (usize, usize) = (3, 7);
const GRASS_LENGTH_PT: (f64, f64) = (5.0, 14.0);
const GRASS_SPREAD_RAD: f64 = 0.75;
const GRASS_BEND: f64 = 0.35;
const GRASS_WIDTH_PT: f64 = 1.1;
const GRASS_SAMPLES: usize = 8;
const GRASS_LEAN_SHORTEN: f64 = 0.4;
const GRASS_HUE_JITTER_NM: f64 = 25.0;
const GRASS_FADE: (f64, f64) = (0.0, 0.12);
const GRASS_SINK_PT: f64 = 0.5;
pub const CELL_PT: f64 = 2.0;
const PAPER_INSET_PT: f64 = 14.0;
const TEXT_PAD_PT: f64 = 5.0;

#[derive(Clone, Copy)]
struct PlantForm {
    weight: f64,
    height_share: (f64, f64),
    shoots: (usize, usize),
    shoot_at: (f64, f64),
    shoot_share: (f64, f64),
}

const PLANT_FORMS: [PlantForm; 3] = [
    PlantForm { weight: 0.3, height_share: (0.7, 1.0), shoots: (0, 1), shoot_at: (0.4, 0.7), shoot_share: (0.2, 0.35) },
    PlantForm { weight: 0.35, height_share: (0.38, 0.62), shoots: (2, 4), shoot_at: (0.15, 0.65), shoot_share: (0.35, 0.6) },
    PlantForm { weight: 0.35, height_share: (0.12, 0.3), shoots: (0, 0), shoot_at: (0.5, 0.5), shoot_share: (0.0, 0.0) },
];

struct Seated {
    center: Vec2,
    radius_pt: f64,
    motif: Entry<dyn Motif>,
    hanging: bool,
}

#[derive(Clone, Copy)]
struct Stem {
    heading_rad: f64,
    length_pt: f64,
    bend_rad: f64,
    sway_rad: f64,
    width_pt: (f64, f64),
    vigor: f64,
}

struct Hill {
    base: Vec2,
    half_width_pt: f64,
    height_pt: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub place: Place,
    pub area: Rect,
}

pub struct PageSpec<'a> {
    pub width_pt: f64,
    pub height_pt: f64,
    pub text_block: Rect,
    pub ink: &'a [Rect],
    pub placements: &'a [Placement],
    pub seed: u64,
    pub recipe: &'a Recipe,
    pub density: f64,
}

fn plant_form_pick(rng: &mut Rng) -> PlantForm {
    let mut roll = rng.unit() * PLANT_FORMS.iter().map(|f| f.weight).sum::<f64>();
    for form in PLANT_FORMS {
        if roll < form.weight {
            return form;
        }
        roll -= form.weight;
    }
    PLANT_FORMS[0]
}

fn grass_add(layers: &mut Layers, space: &Space, rng: &mut Rng, palette: &Palette, base: Vec2) {
    for _ in 0..rng.index(GRASS_BLADES.0, GRASS_BLADES.1 + 1) {
        let lean_rad = rng.jitter() * GRASS_SPREAD_RAD;
        let length_pt = rng.range_of(GRASS_LENGTH_PT) * (1.0 - GRASS_LEAN_SHORTEN * lean_rad.abs());
        let along = Vec2::from_angle(PI / 2.0 + lean_rad);
        let sideways = along.perpendicular() * (lean_rad.signum() * -GRASS_BEND * length_pt);
        let points = path_sample(GRASS_SAMPLES, |t| base + along * (length_pt * t) + sideways * (t * t));
        if !points.iter().all(|&p| space.is_free(p)) {
            continue;
        }
        let blade = ribbon(&points, |k| GRASS_WIDTH_PT * (1.0 - k as f64 / GRASS_SAMPLES as f64));
        let hue_nm = saturated_nm(palette.leaf_nm + rng.jitter() * GRASS_HUE_JITTER_NM);
        layers.accents.polygon_add(tint(hue_nm, rng.range_of(GRASS_FADE)), 0.0, &blade);
    }
}

fn focal_find(space: &Space, region: Rect) -> Option<(Vec2, f64)> {
    let x_end_pt = region.x0_pt + region.width_pt() * FOCAL_SEARCH_SHARE;
    let height_pt = region.height_pt();
    let mut best: Option<(Vec2, f64)> = None;
    let mut y = region.y0_pt;
    while y <= region.y1_pt {
        let mut x = region.x0_pt;
        while x <= x_end_pt {
            let p = Vec2::new(x, y);
            let edge_pt = (x - region.x0_pt).min(y - region.y0_pt).min(region.y1_pt - y);
            let radius_pt = (space.clearance(p) - GAP_PT).min(edge_pt).min(FOCAL_RADIUS_MAX_PT).min(height_pt * 0.5);
            if best.is_none_or(|b| radius_pt > b.1) {
                best = Some((p, radius_pt));
            }
            x += FOCAL_SEARCH_STEP_PT;
        }
        y += FOCAL_SEARCH_STEP_PT;
    }
    best.filter(|b| b.1 >= FOCAL_RADIUS_MIN_PT)
}

fn sites_seat(space: &mut Space, growth: &Growth, recipe: &Recipe, site_scale_pt: f64, palette: &Palette, layers: &mut Layers) -> Vec<Seated> {
    let mut seated = Vec::new();
    for (i, site) in growth.sites.iter().enumerate() {
        let motif = recipe.motifs[(i + 1) % recipe.motifs.len()];
        let standing = motif.1.standing_height();
        let mut radius_pt = site_scale_pt * site.share;
        while radius_pt >= SITE_RADIUS_MIN_PT {
            let center = site.anchor + standing.map_or(site.toward * (radius_pt + site.stalk_pt), |height| Vec2::new(0.0, radius_pt * height));
            if space.disc_is_free(center, radius_pt + GAP_PT) {
                space.disc_block(center, radius_pt + GAP_PT, f64::INFINITY);
                if standing.is_none() {
                    let bend = site.toward.perpendicular() * (site.stalk_pt * STALK_BEND);
                    let stalk = [site.anchor, site.anchor + site.toward * (site.stalk_pt * 0.5) + bend, center];
                    layers.lines.polyline_add(palette.stem, HAIRLINE_PT * STALK_WIDTH, &stalk);
                }
                seated.push(Seated { center, radius_pt, motif, hanging: standing.is_none() });
                break;
            }
            radius_pt *= SITE_SHRINK;
        }
    }
    seated
}

fn strands_paint(strands: &[Strand], visible: &[Vec<bool>], seated: &[Seated], palette: &Palette, layers: &mut Layers) {
    let shown = |p: Vec2| seated.iter().filter(|structure| structure.hanging).all(|structure| (p - structure.center).length() > structure.radius_pt);
    let mut run: Vec<usize> = Vec::new();
    for (strand, strand_visible) in strands.iter().zip(visible) {
        for k in 0..=strand.last() + 1 {
            if k <= strand.last() && strand_visible[k] && shown(strand.points[k]) {
                run.push(k);
                continue;
            }
            if run.len() >= 2 {
                let points: Vec<Vec2> = run.iter().map(|&i| strand.points[i]).collect();
                layers.wood.polygon_add(palette.stem, 0.0, &ribbon(&points, |i| strand.width_pt(run[i]) * STRAND_WIDTH_SHARE));
            }
            run.clear();
        }
    }
}

fn ornaments_grow(recipe: &Recipe, bed: &Bed, rng: &Rng, layers: &mut Layers) {
    for (name, ornament) in recipe.ornaments.iter().filter(|o| o.1.places().contains(&bed.place)) {
        ornament.grow(bed, &mut rng.fork(name), layers);
    }
}

fn bed_finish(painter: &mut Painter, rng: &Rng, recipe: &Recipe, bed: &Bed, visible: &[Vec<bool>], seated: &[Seated], mut layers: Layers) {
    strands_paint(&bed.growth.strands, visible, seated, bed.palette, &mut layers);
    ornaments_grow(recipe, bed, rng, &mut layers);
    layers.paint(painter);
    for (i, structure) in seated.iter().enumerate() {
        structure.motif.1.draw(painter, &mut rng.fork_index(structure.motif.0, i as u64), structure.center, structure.radius_pt);
    }
}

pub fn banner(painter: &mut Painter, space: &mut Space, rng: &mut Rng, recipe: &Recipe, region: Rect, place: Place) {
    let Some((focal_center, focal_radius_pt)) = focal_find(space, region) else { return };
    let root = if recipe.focal {
        Root { center: focal_center, radius_pt: focal_radius_pt, site_scale_pt: focal_radius_pt }
    } else {
        Root { center: Vec2::new(region.x0_pt, focal_center.y), radius_pt: 0.0, site_scale_pt: focal_radius_pt }
    };
    let palette = recipe.palette();
    let growth = recipe.carrier.1.grow(&mut rng.fork(recipe.carrier.0), region, root);
    if recipe.focal {
        space.disc_block(root.center, root.radius_pt + GAP_PT, f64::INFINITY);
    }
    let visible: Vec<Vec<bool>> = growth.strands.iter().map(|s| s.points.iter().map(|&p| space.is_free(p)).collect()).collect();
    let mut layers = Layers::default();
    let mut seated = Vec::new();
    if recipe.focal {
        seated.push(Seated { center: root.center, radius_pt: root.radius_pt, motif: recipe.motifs[0], hanging: true });
    }
    seated.extend(sites_seat(space, &growth, recipe, root.site_scale_pt, &palette, &mut layers));
    let bed = Bed { place, space, region, growth: &growth, crowns: &[], root, palette: &palette };
    bed_finish(painter, rng, recipe, &bed, &visible, &seated, layers);
}

/// how far the stem can reach left of `end` with the curl at its tip still in free space
fn sprig_reach_pt(space: &Space, end: Vec2) -> f64 {
    let mut reach_pt = 0.0;
    while reach_pt < SPRIG_LENGTH_PT.1 {
        let at = end - Vec2::new(reach_pt + SPRIG_REACH_STEP_PT + 2.0 * SPRIG_CURL_RADIUS_PT, 0.0);
        if [-SPRIG_BAND_PT, 0.0, SPRIG_BAND_PT].iter().any(|&dy| !space.is_free(at + Vec2::new(0.0, dy))) {
            break;
        }
        reach_pt += SPRIG_REACH_STEP_PT;
    }
    reach_pt.max(SPRIG_LENGTH_PT.0)
}

pub fn sprig(painter: &mut Painter, space: &mut Space, rng: &mut Rng, recipe: &Recipe, index: usize, center: Vec2, radius_pt: f64) {
    let palette = recipe.palette();
    let motif = recipe.motifs[index % recipe.motifs.len()];
    let end = center + Vec2::from_angle(PI + SPRIG_JOIN_RAD) * radius_pt;
    let length_pt = sprig_reach_pt(space, end);
    let start = end + Vec2::new(-length_pt, -SPRIG_SAG_PT * 0.5);
    let wave_pt = SPRIG_WAVE_PT * rng.range_of(SPRIG_WAVE_SHARE) * (length_pt / SPRIG_LENGTH_PT.1);
    let points =
        path_sample(SPRIG_SAMPLES, |t| start + (end - start) * t + Vec2::new(0.0, -SPRIG_SAG_PT * (PI * t).sin() + wave_pt * (TAU * t).sin()));
    let stem = Strand { points, width_root_pt: SPRIG_WIDTH_PT.0, width_tip_pt: SPRIG_WIDTH_PT.1, vigor: SPRIG_VIGOR };
    let mut layers = Layers::default();
    layers.wood.polygon_add(palette.stem, 0.0, &ribbon(&stem.points, |k| stem.width_pt(k)));
    layers.lines.polyline_add(
        palette.stem,
        HAIRLINE_PT,
        &curl(stem.points[0], stem.heading(0) + PI - SPRIG_CURL_OFFSET_RAD, 1.0, SPRIG_CURL_RADIUS_PT, SPRIG_CURL_TURNS),
    );
    layers.lines.polyline_add(palette.stem, HAIRLINE_PT * STALK_WIDTH, &[end, center]);
    layers.claim(center, radius_pt + GAP_PT);
    if recipe.ornaments.iter().any(|o| o.1.places().contains(&Place::Sprig)) {
        let region = Rect { x0_pt: start.x, y0_pt: center.y - radius_pt, x1_pt: center.x + radius_pt, y1_pt: center.y + radius_pt }
            .inflate(SPRIG_REGION_PAD_PT);
        let growth = Growth { strands: vec![stem], sites: Vec::new() };
        let root = Root { center, radius_pt, site_scale_pt: radius_pt };
        let bed = Bed { place: Place::Sprig, space, region, growth: &growth, crowns: &[], root, palette: &palette };
        ornaments_grow(recipe, &bed, rng, &mut layers);
    } else {
        for (share, side) in SPRIG_LEAVES {
            let k = (share * SPRIG_SAMPLES as f64) as usize;
            layers.leaf_add(&palette, stem.points[k], stem.heading(k) + side * SPRIG_LEAF_ANGLE_RAD, rng.range_of(SPRIG_LEAF_PT), share);
        }
    }
    layers.paint(painter);
    motif.1.draw(painter, &mut rng.fork(motif.0), center, radius_pt);
    space.disc_block(center, radius_pt + GAP_PT, f64::INFINITY);
}

fn stem_grow(space: &Space, root: Vec2, stem: &Stem) -> Option<Strand> {
    let Stem { heading_rad, length_pt, bend_rad, sway_rad, width_pt, vigor } = *stem;
    let step_pt = length_pt / MEADOW_STEM_SAMPLES as f64;
    let mut points = path_walk(root, MEADOW_STEM_SAMPLES, |t| Vec2::from_angle(heading_rad + bend_rad * t + sway_rad * (TAU * t).sin()) * step_pt);
    let free = 1 + points[1..].iter().take_while(|&&p| space.is_free(p)).count();
    points.truncate(free);
    let strand = Strand { points, width_root_pt: width_pt.0, width_tip_pt: width_pt.1, vigor };
    (strand.length_pt() >= MEADOW_STRAND_MIN_PT).then_some(strand)
}

fn hills_top_pt(hills: &[Hill], floor_y_pt: f64, x_pt: f64) -> f64 {
    hills
        .iter()
        .map(|hill| floor_y_pt + hill.height_pt * (1.0 - ((x_pt - hill.base.x) / hill.half_width_pt).powi(2)).max(0.0).sqrt())
        .fold(floor_y_pt, f64::max)
}

fn ground_lay(layers: &mut Layers, space: &Space, rng: &mut Rng, palette: &Palette, region: Rect) -> Vec<Hill> {
    let width_pt = region.width_pt();
    let floor_y_pt = region.y0_pt;
    let mut hills: Vec<Hill> = (0..=(width_pt / MEADOW_HILL_SPACING_PT).ceil() as usize)
        .map(|_| {
            let half_width_pt = rng.range_of(MEADOW_HILL_HALF_WIDTH_PT);
            Hill { base: Vec2::new(rng.range(region.x0_pt, region.x1_pt), floor_y_pt), half_width_pt, height_pt: rng.range_of(MEADOW_HILL_HEIGHT_PT) }
        })
        .collect();
    hills.push(Hill {
        base: Vec2::new(region.center().x, floor_y_pt),
        half_width_pt: width_pt * MEADOW_BED_HALF_WIDTH_SHARE,
        height_pt: MEADOW_BED_PT,
    });
    for hill in &hills {
        for (pebble, depth) in pebbles(rng, hill.base, hill.half_width_pt, hill.height_pt, MEADOW_PEBBLE_PT) {
            if pebble.iter().all(|&c| space.is_free(c) && c.x > region.x0_pt && c.x < region.x1_pt) {
                let hue_nm = saturated_nm(palette.leaf_nm + MEADOW_PEBBLE_HUE_OFFSET_NM + rng.jitter() * MEADOW_PEBBLE_HUE_JITTER_NM);
                layers.foliage_outlined.outlined_add(
                    tint(hue_nm, MEADOW_PEBBLE_FADE.0 + (MEADOW_PEBBLE_FADE.1 - MEADOW_PEBBLE_FADE.0) * depth),
                    ink(hue_nm, MEADOW_PEBBLE_RIM_FADE + MEADOW_PEBBLE_RIM_FADE_PER_DEPTH * depth),
                    HAIRLINE_PT * MEADOW_PEBBLE_RIM_WIDTH,
                    &pebble,
                );
            }
        }
    }
    hills
}

pub fn meadow(painter: &mut Painter, space: &mut Space, rng: &mut Rng, recipe: &Recipe, region: Rect) {
    let palette = recipe.palette();
    let mut layers = Layers::default();
    let floor_y_pt = region.y0_pt;
    let hills = ground_lay(&mut layers, space, rng, &palette, region);
    let mut x = region.x0_pt + rng.range(0.0, GRASS_SPACING_PT.1);
    while x < region.x1_pt {
        grass_add(&mut layers, space, rng, &palette, Vec2::new(x, hills_top_pt(&hills, floor_y_pt, x) - GRASS_SINK_PT));
        x += rng.range_of(GRASS_SPACING_PT);
    }
    let reach_pt = region.y1_pt - floor_y_pt - MEADOW_HEADROOM_PT;
    let mut strands = Vec::new();
    let mut tips: Vec<(Site, f64)> = Vec::new();
    let mut x = region.x0_pt + MEADOW_EDGE_PT + rng.range(0.0, MEADOW_PLANT_SPACING_PT.0);
    while x < region.x1_pt - MEADOW_EDGE_PT {
        let root = Vec2::new(x, hills_top_pt(&hills, floor_y_pt, x) - MEADOW_ROOT_SINK_PT);
        x += rng.range_of(MEADOW_PLANT_SPACING_PT);
        let form = plant_form_pick(rng);
        let height_pt = reach_pt * rng.range_of(form.height_share);
        let Some(main) = stem_grow(
            space,
            root,
            &Stem {
                heading_rad: PI / 2.0 + rng.jitter() * MEADOW_LEAN_RAD,
                length_pt: height_pt,
                bend_rad: rng.jitter() * MEADOW_BEND_RAD,
                sway_rad: rng.jitter() * MEADOW_SWAY_RAD,
                width_pt: MEADOW_STEM_WIDTH_PT,
                vigor: rng.range_of(MEADOW_STEM_VIGOR),
            },
        ) else {
            continue;
        };
        for _ in 0..rng.index(form.shoots.0, form.shoots.1 + 1) {
            let k = (rng.range_of(form.shoot_at) * main.last() as f64) as usize;
            let side = rng.sign();
            let heading = main.heading(k) + side * rng.range_of(MEADOW_SHOOT_ANGLE_RAD);
            let length_pt = height_pt * rng.range_of(form.shoot_share);
            if let Some(shoot) = stem_grow(
                space,
                main.points[k],
                &Stem {
                    heading_rad: heading,
                    length_pt,
                    bend_rad: -side * rng.range_of(MEADOW_SHOOT_TURN_UP_RAD),
                    sway_rad: 0.0,
                    width_pt: (main.width_pt(k) * MEADOW_SHOOT_WIDTH_SHARE, MEADOW_SHOOT_TIP_WIDTH_PT),
                    vigor: MEADOW_SHOOT_VIGOR,
                },
            ) {
                tips.push((shoot.tip_site(0.0, 1.0), length_pt));
                strands.push(shoot);
            }
        }
        tips.push((main.tip_site(0.0, 1.0), main.length_pt()));
        strands.push(main);
    }
    tips.sort_by(|a, b| b.1.total_cmp(&a.1));
    let carrying = (tips.len() / MEADOW_STRUCTURE_EVERY).max(1).min(tips.len());
    let mut crowns: Vec<Site> = tips.into_iter().map(|tip| tip.0).collect();
    let sites: Vec<Site> = crowns.drain(..carrying).collect();
    let growth = Growth { strands, sites };
    let root = Root { center: Vec2::new(region.center().x, floor_y_pt), radius_pt: 0.0, site_scale_pt: MEADOW_STRUCTURE_RADIUS_PT };
    let seated = sites_seat(space, &growth, recipe, root.site_scale_pt, &palette, &mut layers);
    let visible: Vec<Vec<bool>> = growth.strands.iter().map(|s| vec![true; s.points.len()]).collect();
    let bed = Bed { place: Place::Meadow, space, region, growth: &growth, crowns: &crowns, root, palette: &palette };
    bed_finish(painter, rng, recipe, &bed, &visible, &seated, layers);
}

fn paper_inner(spec: &PageSpec) -> Rect {
    Rect { x0_pt: 0.0, y0_pt: 0.0, x1_pt: spec.width_pt, y1_pt: spec.height_pt }.inflate(-PAPER_INSET_PT)
}

fn space_build(spec: &PageSpec) -> Space {
    let mut space = Space::create(spec.width_pt, spec.height_pt, CELL_PT);
    space.open(paper_inner(spec));
    if spec.ink.is_empty() && spec.placements.is_empty() {
        space.block(spec.text_block.inflate(TEXT_PAD_PT));
    }
    for rect in spec.ink {
        space.block(rect.inflate(TEXT_PAD_PT));
    }
    space.distance_update();
    space
}

fn fill(painter: &mut Painter, space: &mut Space, rng: &mut Rng, recipe: &Recipe, density: f64) {
    if let [(_, motif)] = recipe.motifs.as_slice() {
        motif.fill(painter, space, rng, density);
        return;
    }
    let (radius_min_pt, radius_max_pt) =
        recipe.motifs.iter().map(|m| m.1.spot_radius_pt()).fold((f64::INFINITY, 0.0f64), |range, spot| (range.0.min(spot.0), range.1.max(spot.1)));
    for (i, (center, radius_pt)) in spots_pack(space, rng, radius_min_pt, radius_max_pt, density).into_iter().enumerate() {
        recipe.motifs[i % recipe.motifs.len()].1.draw(painter, rng, center, radius_pt);
    }
}

pub fn page_render(spec: &PageSpec) -> Painter {
    let mut space = space_build(spec);
    let rng = Rng::new(spec.seed).fork(&spec.recipe.motif_names());
    let mut painter = Painter::create();
    let mut sprig_index = rng.fork("sprig").index(0, spec.recipe.motifs.len());
    for (i, placement) in spec.placements.iter().enumerate() {
        let mut placement_rng = rng.fork_index("placement", i as u64);
        let area = placement.area;
        match placement.place {
            Place::Banner | Place::Divider => banner(&mut painter, &mut space, &mut placement_rng, spec.recipe, area, placement.place),
            Place::Sprig => {
                let radius_pt = 0.5 * area.width_pt().min(area.height_pt());
                sprig(&mut painter, &mut space, &mut placement_rng, spec.recipe, sprig_index, area.center(), radius_pt);
                sprig_index += 1;
            }
            Place::Meadow => {
                let region = area.intersect(paper_inner(spec));
                if region.is_proper() {
                    meadow(&mut painter, &mut space, &mut placement_rng, spec.recipe, region);
                }
            }
        }
    }
    if spec.density > 0.0 {
        fill(&mut painter, &mut space, &mut rng.fork("fill"), spec.recipe, spec.density);
    }
    painter
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{carrier, motif, ornament};

    const A4_PT: (f64, f64) = (597.5, 845.0);

    fn page(recipe: &Recipe, seed: u64) -> Vec<u8> {
        let text_block = Rect { x0_pt: 90.0, y0_pt: 120.0, x1_pt: 507.0, y1_pt: 760.0 };
        let ink = [Rect { x0_pt: 90.0, y0_pt: 600.0, x1_pt: 400.0, y1_pt: 640.0 }, Rect { x0_pt: 90.0, y0_pt: 330.0, x1_pt: 507.0, y1_pt: 560.0 }];
        let placements = [
            Placement { place: Place::Banner, area: Rect { x0_pt: 30.0, y0_pt: 594.0, x1_pt: 567.0, y1_pt: 825.0 } },
            Placement { place: Place::Sprig, area: Rect { x0_pt: 483.0, y0_pt: 608.0, x1_pt: 507.0, y1_pt: 632.0 } },
            Placement { place: Place::Divider, area: Rect { x0_pt: 90.0, y0_pt: 570.0, x1_pt: 507.0, y1_pt: 595.0 } },
            Placement { place: Place::Meadow, area: Rect { x0_pt: 65.0, y0_pt: 108.0, x1_pt: 532.0, y1_pt: 308.0 } },
        ];
        let spec = PageSpec { width_pt: A4_PT.0, height_pt: A4_PT.1, text_block, ink: &ink, placements: &placements, seed, recipe, density: 0.3 };
        page_render(&spec).finish()
    }

    #[test]
    fn every_generator_draws_a_page() {
        let names = motif::ALL.iter().map(|m| format!("motif={}", m.0)).chain(carrier::ALL.iter().map(|c| format!("carrier={}", c.0)));
        for text in names.chain(ornament::ALL.iter().map(|o| format!("motif=knot+curve;ornament={}", o.0))) {
            let recipe = Recipe::parse(&text).expect("registered names parse");
            assert!(page(&recipe, 7).len() > 100, "{text} drew nothing");
        }
    }

    #[test]
    fn pages_are_deterministic() {
        let recipe = Recipe::parse("preset=garden").expect("valid recipe");
        assert_eq!(page(&recipe, 3), page(&recipe, 3));
    }
}
