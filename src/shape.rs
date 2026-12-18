use std::f64::consts::{FRAC_1_SQRT_2, GOLDEN_RATIO as PHI, PI, TAU};

use crate::{
    geometry::{SQRT3_HALF, Vec2, signed_area},
    rng::Rng,
};

pub const GOLDEN_ANGLE_RAD: f64 = 2.399_963_229_728_653;
const KOCH_BUMP: f64 = 0.288_675_134_594_812_9;
const LENS_WIDTH_EXPONENT: f64 = 0.8;
const CURL_SAMPLES: usize = 24;
const CURL_TIGHTEN: f64 = 0.7;
const FERN_RIB_SAMPLES: usize = 10;
/// a rib gets a sample per this length, so a pinnule of a point or two is a short line and not ten samples
const FERN_SAMPLE_PT: f64 = 1.5;
/// pinnules shorter than this are below what a hairline shows
const FERN_PINNULE_MIN_PT: f64 = 0.8;
const FERN_PINNAE: usize = 7;
const FERN_PINNA_ANGLE_RAD: f64 = 1.0;
const FERN_PINNA_SHARE: f64 = 0.42;
const FERN_PINNA_OFFSET: f64 = 0.6;
const FERN_PINNA_TAPER: f64 = 0.8;
const FERN_PINNA_CURL_SHARE: f64 = 0.6;
const HOPPER_TWIST_RAD: f64 = 0.06;
const DENDRITE_BRANCHES: usize = 4;
const DENDRITE_BRANCH_ANGLE_RAD: f64 = PI / 3.0;
const DENDRITE_BRANCH_SHARE: f64 = 0.4;
const DENDRITE_BRANCH_TAPER: f64 = 0.7;
const FLORET_RADIUS_SHARE: (f64, f64) = (0.25, 0.3);
const ROSE_SAMPLES_PER_PETAL: usize = 24;
const CURVE_SAMPLES: usize = 120;
const MAURER_STEPS: u32 = 360;
const SPIROGRAPH_SAMPLES_PER_TURN: usize = 72;
const BUTTERFLY_SAMPLES: usize = 160;
const BUTTERFLY_VEIN_TURNS: f64 = 12.0;
const PEBBLE_JITTER: f64 = 0.4;
const PEBBLE_RIM_KEEP: f64 = 1.05;
const PEBBLE_SHRINK: f64 = 0.86;
const SOLID_EDGE_TOLERANCE: f64 = 1.01;
const COLLINEAR_DETERMINANT_MAX: f64 = 1e-12;

pub fn path_sample<Point>(samples: usize, point: Point) -> Vec<Vec2>
where
    Point: Fn(f64) -> Vec2,
{
    (0..=samples).map(|k| point(k as f64 / samples as f64)).collect()
}

pub fn path_walk<Step>(from: Vec2, samples: usize, step: Step) -> Vec<Vec2>
where
    Step: Fn(f64) -> Vec2,
{
    let mut at = from;
    let mut points = vec![at];
    for k in 1..=samples {
        at = at + step(k as f64 / samples as f64);
        points.push(at);
    }
    points
}

/// How a spiral winds: its heading turns with the walked share to `curl_power`, and its steps shorten by `tighten`.
#[derive(Clone, Copy)]
pub struct Spiral {
    pub samples: usize,
    pub curl_power: f64,
    pub tighten: f64,
}

const CURL: Spiral = Spiral { samples: CURL_SAMPLES, curl_power: 2.0, tighten: CURL_TIGHTEN };

/// a spiral from `from` that leaves along `heading` and winds `turns` times, toward the left for a positive `turn`
pub fn spiral(from: Vec2, heading: f64, turn: f64, radius_pt: f64, turns: f64, form: Spiral) -> Vec<Vec2> {
    let step_pt = radius_pt * TAU * turns / form.samples as f64;
    path_walk(from, form.samples, |t| Vec2::from_angle(heading + turn * TAU * turns * t.powf(form.curl_power)) * (step_pt * (1.0 - form.tighten * t)))
}

pub fn curl(from: Vec2, heading: f64, turn: f64, radius_pt: f64, turns: f64) -> Vec<Vec2> {
    spiral(from, heading, turn, radius_pt, turns, CURL)
}

pub const fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// A trochoid around the origin, scaled to reach 1, closed after `samples` points.
///
/// A circle of radius `rolling` rolls inside (`sign` 1) or outside (`sign` -1) a fixed circle of radius `fixed`,
/// carrying a pen `pen` of its radii from its center.
pub fn trochoid(fixed: u32, rolling: u32, sign: f64, pen: f64, samples: usize) -> Vec<Vec2> {
    let period = TAU * f64::from(rolling / gcd(fixed, rolling));
    let (fixed, rolling) = (f64::from(fixed), f64::from(rolling));
    let arm = fixed - sign * rolling;
    let ratio = arm / rolling;
    let distance = pen * rolling;
    let extent = arm + distance;
    (0..samples)
        .map(|i| {
            let t = period * i as f64 / samples as f64;
            Vec2::new(arm * t.cos() + sign * distance * (ratio * t).cos(), arm * t.sin() - distance * (ratio * t).sin()) * (1.0 / extent)
        })
        .collect()
}

/// A rose r = cos(k theta) with k = numerator / denominator, lifted by `pen` and scaled to reach 1, around the origin.
///
/// Without a lift a rose of odd numerator times denominator retraces itself after half its period, so it stops there.
pub fn rose_curve(numerator: u32, denominator: u32, pen: f64, samples: usize) -> Vec<Vec2> {
    let k = f64::from(numerator) / f64::from(denominator);
    let retraces = pen == 0.0 && (numerator * denominator) % 2 == 1;
    let span = if retraces { PI } else { TAU } * f64::from(denominator);
    (0..samples)
        .map(|i| {
            let theta = span * i as f64 / samples as f64;
            Vec2::from_angle(theta) * ((pen + (k * theta).cos()) / (1.0 + pen))
        })
        .collect()
}

pub fn ribbon<Width>(points: &[Vec2], width_pt: Width) -> Vec<Vec2>
where
    Width: Fn(usize) -> f64,
{
    let count = points.len();
    let mut left = Vec::with_capacity(2 * count);
    let mut right = Vec::with_capacity(count);
    for i in 0..count {
        let direction = points[(i + 1).min(count - 1)] - points[i.saturating_sub(1)];
        let normal = direction.perpendicular() * (0.5 * width_pt(i) / direction.length().max(1e-12));
        left.push(points[i] + normal);
        right.push(points[i] - normal);
    }
    left.extend(right.into_iter().rev());
    left
}

fn loop_sample<Point>(samples: usize, point: Point) -> Vec<Vec2>
where
    Point: Fn(f64) -> Vec2,
{
    (0..samples).map(|k| point(k as f64 / samples as f64 * TAU)).collect()
}

pub fn centroid(points: &[Vec2]) -> Vec2 {
    points.iter().fold(Vec2::new(0.0, 0.0), |sum, &p| sum + p) * (1.0 / points.len() as f64)
}

fn turn_cross(o: Vec2, a: Vec2, b: Vec2) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

fn koch_outline(points: &[Vec2], depth: u32, amplitude: f64) -> Vec<Vec2> {
    let outward = if signed_area(points) > 0.0 { -1.0 } else { 1.0 };
    let mut outline = points.to_vec();
    for _ in 0..depth {
        let count = outline.len();
        let mut next = Vec::with_capacity(count * 4);
        for i in 0..count {
            let (from, to) = (outline[i], outline[(i + 1) % count]);
            let along = to - from;
            let apex = from + along * 0.5 + along.perpendicular() * (outward * KOCH_BUMP * amplitude);
            next.extend([from, from + along * (1.0 / 3.0), apex, from + along * (2.0 / 3.0)]);
        }
        outline = next;
    }
    outline
}

/// Koch serrations on a leaf outline, by the first `(length_min_pt, depth, amplitude)` step the leaf's length reaches;
/// a leaf shorter than every step keeps its smooth outline.
pub fn serrate(outline: Vec<Vec2>, length_pt: f64, steps: &[(f64, u32, f64)]) -> Vec<Vec2> {
    match steps.iter().find(|step| length_pt >= step.0) {
        Some(&(_, depth, amplitude)) => koch_outline(&outline, depth, amplitude),
        None => outline,
    }
}

pub fn lens(base: Vec2, heading: f64, length_pt: f64, width: f64, samples: usize) -> Vec<Vec2> {
    lens_with_profile(base, heading, length_pt, samples, |t| length_pt * width * 0.5 * (PI * t.powf(LENS_WIDTH_EXPONENT)).sin())
}

pub fn lens_with_profile<HalfWidth>(base: Vec2, heading: f64, length_pt: f64, samples: usize, half_width_pt: HalfWidth) -> Vec<Vec2>
where
    HalfWidth: Fn(f64) -> f64,
{
    let along = Vec2::from_angle(heading);
    let across = along.perpendicular();
    let side = |sign: f64, t: f64| base + along * (length_pt * t) + across * (sign * half_width_pt(t));
    let mut points: Vec<Vec2> = (0..=samples).map(|k| side(1.0, k as f64 / samples as f64)).collect();
    points.extend((1..samples).rev().map(|k| side(-1.0, k as f64 / samples as f64)));
    points
}

pub fn fern(base: Vec2, heading: f64, length_pt: f64, curl: f64, depth: u32) -> Vec<(u32, Vec<Vec2>)> {
    let samples = ((length_pt / FERN_SAMPLE_PT).ceil() as usize).clamp(2, FERN_RIB_SAMPLES);
    let rib = path_walk(base, samples, |t| Vec2::from_angle(heading + curl * t) * (length_pt / samples as f64));
    let mut lines = vec![(0, rib.clone())];
    if depth == 0 {
        return lines;
    }
    for i in 0..FERN_PINNAE {
        let t = (i as f64 + FERN_PINNA_OFFSET) / (FERN_PINNAE as f64 + FERN_PINNA_OFFSET);
        let pinna_pt = length_pt * FERN_PINNA_SHARE * (1.0 - FERN_PINNA_TAPER * t);
        if depth == 1 && pinna_pt < FERN_PINNULE_MIN_PT {
            continue;
        }
        let k = ((t * samples as f64) as usize).min(samples - 1);
        let rib_heading = heading + curl * t;
        for side in [1.0, -1.0] {
            let at = rib[k] + (rib[k + 1] - rib[k]) * (t * samples as f64 - k as f64);
            let pinna = fern(at, rib_heading + side * FERN_PINNA_ANGLE_RAD, pinna_pt, curl * FERN_PINNA_CURL_SHARE * side, depth - 1);
            lines.extend(pinna.into_iter().map(|(level, line)| (level + 1, line)));
        }
    }
    lines
}

/// the vertex of a hopper terrace that points back along its heading, where a stem meets it
pub const HOPPER_BACK_VERTEX: usize = 3;

/// A hopper crystal: hexagonal terraces, each smaller and slightly twisted, stretched by `aspect` along `heading`.
pub fn hopper(center: Vec2, heading: f64, radius_pt: f64, aspect: f64, terraces: usize) -> Vec<Vec<Vec2>> {
    let along = Vec2::from_angle(heading);
    let across = along.perpendicular();
    (0..terraces)
        .map(|terrace| {
            let r = radius_pt * (1.0 - terrace as f64 / terraces as f64);
            let twist = terrace as f64 * HOPPER_TWIST_RAD;
            (0..6)
                .map(|k| {
                    let angle = TAU * f64::from(k) / 6.0 + twist;
                    center + along * (angle.cos() * r * aspect) + across * (angle.sin() * r)
                })
                .collect()
        })
        .collect()
}

pub fn dendrite(base: Vec2, heading: f64, length_pt: f64, depth: u32) -> Vec<[Vec2; 2]> {
    let tip = base + Vec2::from_angle(heading) * length_pt;
    let mut segments = vec![[base, tip]];
    if depth == 0 {
        return segments;
    }
    for i in 0..DENDRITE_BRANCHES {
        let t = (i as f64 + 1.0) / (DENDRITE_BRANCHES as f64 + 1.0);
        let at = base + (tip - base) * t;
        let branch_length_pt = length_pt * DENDRITE_BRANCH_SHARE * (1.0 - DENDRITE_BRANCH_TAPER * t);
        for side in [1.0, -1.0] {
            segments.extend(dendrite(at, heading + side * DENDRITE_BRANCH_ANGLE_RAD, branch_length_pt, depth - 1));
        }
    }
    segments
}

pub fn sierpinski(base: Vec2, heading: f64, length_pt: f64, depth: u32) -> Vec<[Vec2; 3]> {
    let along = Vec2::from_angle(heading);
    let half = along.perpendicular() * (length_pt / 3.0f64.sqrt());
    let mut triangles = vec![[base + half, base - half, base + along * length_pt]];
    for _ in 0..depth {
        triangles = triangles
            .iter()
            .flat_map(|&[a, b, c]| {
                let (ab, bc, ca) = ((a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5);
                [[a, ab, ca], [ab, b, bc], [ca, bc, c]]
            })
            .collect();
    }
    triangles
}

pub fn rose(center: Vec2, radius_pt: f64, numerator: u32, denominator: u32, turn: f64) -> Vec<Vec2> {
    let samples = ROSE_SAMPLES_PER_PETAL * (numerator * denominator).max(1) as usize;
    rose_curve(numerator, denominator, 0.0, samples).into_iter().map(|p| center + p.rotate(turn) * radius_pt).collect()
}

pub fn phyllotaxis(center: Vec2, radius_pt: f64, count: usize) -> Vec<(Vec2, f64)> {
    let spacing = radius_pt / (count as f64).sqrt();
    (1..=count)
        .map(|n| {
            let r = spacing * (n as f64).sqrt();
            (center + Vec2::from_angle(n as f64 * GOLDEN_ANGLE_RAD) * r, spacing * (FLORET_RADIUS_SHARE.0 + FLORET_RADIUS_SHARE.1 * r / radius_pt))
        })
        .collect()
}

pub fn sparkle(center: Vec2, radius_pt: f64, points: u32, inner: f64, turn: f64) -> Vec<Vec2> {
    (0..2 * points)
        .map(|k| center + Vec2::from_angle(turn + PI * f64::from(k) / f64::from(points)) * (radius_pt * if k % 2 == 0 { 1.0 } else { inner }))
        .collect()
}

pub fn star_polygon(center: Vec2, radius_pt: f64, n: u32, k: u32, turn: f64) -> Vec<Vec2> {
    (0..n).map(|i| center + Vec2::from_angle(turn + TAU * f64::from(i * k % n) / f64::from(n)) * radius_pt).collect()
}

pub fn circumcenter(a: Vec2, b: Vec2, c: Vec2) -> Option<Vec2> {
    let (ab, ac) = (b - a, c - a);
    let determinant = 2.0 * (ab.x * ac.y - ab.y * ac.x);
    if determinant.abs() < COLLINEAR_DETERMINANT_MAX {
        return None;
    }
    let (ab2, ac2) = (ab.x * ab.x + ab.y * ab.y, ac.x * ac.x + ac.y * ac.y);
    Some(a + Vec2::new((ac.y * ab2 - ab.y * ac2) / determinant, (ab.x * ac2 - ac.x * ab2) / determinant))
}

fn convex_contains(polygon: &[Vec2], p: Vec2) -> bool {
    let count = polygon.len();
    (0..count).all(|i| turn_cross(polygon[i], polygon[(i + 1) % count], p) >= 0.0)
}

pub fn triangulate(points: &[Vec2]) -> delaunator::Triangulation {
    delaunator::triangulate(&points.iter().map(|p| delaunator::Point { x: p.x, y: p.y }).collect::<Vec<_>>())
}

/// The Voronoi diagram of a set of sites.
///
/// It keeps the Delaunay triangulation, each triangle's circumcenter (a Voronoi vertex) and the closed cells, as (site,
/// corners counterclockwise); sites on the hull have no closed cell.
pub struct Voronoi {
    pub triangulation: delaunator::Triangulation,
    pub centers: Vec<Option<Vec2>>,
    pub cells: Vec<(usize, Vec<Vec2>)>,
}

pub fn voronoi(sites: &[Vec2]) -> Option<Voronoi> {
    if sites.len() < 3 {
        return None;
    }
    let triangulation = triangulate(sites);
    let triangles = triangulation.triangles.as_chunks::<3>().0;
    let mut on_hull = vec![false; sites.len()];
    for &h in &triangulation.hull {
        on_hull[h] = true;
    }
    let centers: Vec<Option<Vec2>> = triangles.iter().map(|t| circumcenter(sites[t[0]], sites[t[1]], sites[t[2]])).collect();
    let mut starts = vec![0; sites.len() + 1];
    for (t, center) in triangles.iter().zip(&centers) {
        if center.is_some() {
            for &site in t {
                starts[site + 1] += 1;
            }
        }
    }
    for site in 0..sites.len() {
        starts[site + 1] += starts[site];
    }
    let mut filled = starts.clone();
    let mut corners = vec![(0.0, Vec2::new(0.0, 0.0)); starts[sites.len()]];
    for (t, center) in triangles.iter().zip(&centers) {
        let Some(center) = *center else { continue };
        for &site in t {
            let offset = center - sites[site];
            corners[filled[site]] = (offset.y.atan2(offset.x), center);
            filled[site] += 1;
        }
    }
    let cells = (0..sites.len())
        .filter(|&site| !on_hull[site] && starts[site + 1] > starts[site])
        .filter_map(|site| {
            let cell = &mut corners[starts[site]..starts[site + 1]];
            cell.sort_by(|a, b| a.0.total_cmp(&b.0));
            let cell: Vec<Vec2> = cell.iter().map(|c| c.1).collect();
            convex_contains(&cell, sites[site]).then_some((site, cell))
        })
        .collect();
    Some(Voronoi { triangulation, centers, cells })
}

pub fn maurer_rose(center: Vec2, radius_pt: f64, n: u32, step_deg: u32, turn: f64) -> Vec<Vec2> {
    (0..=MAURER_STEPS)
        .map(|k| f64::from(k * step_deg % 360).to_radians())
        .map(|theta| center + Vec2::from_angle(theta + turn) * (radius_pt * (f64::from(n) * theta).sin()))
        .collect()
}

/// a hypotrochoid: a wheel of `p` teeth rolling inside a ring of `q`
pub fn spirograph(center: Vec2, radius_pt: f64, p: u32, q: u32, pen: f64, turn: f64) -> Vec<Vec2> {
    let samples = SPIROGRAPH_SAMPLES_PER_TURN * p as usize;
    trochoid(q, p, 1.0, pen, samples).into_iter().map(|point| center + point.rotate(turn) * radius_pt).collect()
}

/// an epicycloid of `cusps` cusps: a unit circle rolling outside a circle of radius `cusps`, its pen on the rim
pub fn epicycloid(center: Vec2, radius_pt: f64, cusps: u32, turn: f64) -> Vec<Vec2> {
    trochoid(cusps, 1, -1.0, 1.0, CURVE_SAMPLES).into_iter().map(|point| center + point.rotate(turn) * radius_pt).collect()
}

pub fn superformula(center: Vec2, radius_pt: f64, m: f64, n: [f64; 3], turn: f64) -> Vec<Vec2> {
    let r = |phi: f64| ((m * phi / 4.0).cos().abs().powf(n[1]) + (m * phi / 4.0).sin().abs().powf(n[2])).powf(-1.0 / n[0]);
    let widest = (0..CURVE_SAMPLES).map(|i| r(i as f64 / CURVE_SAMPLES as f64 * TAU)).fold(0.0, f64::max);
    loop_sample(CURVE_SAMPLES, |theta| center + Vec2::from_angle(theta + turn) * (radius_pt / widest * r(theta)))
}

pub fn lissajous(center: Vec2, radius_pt: f64, a: u32, b: u32, turn: f64) -> Vec<Vec2> {
    let (a, b) = (f64::from(a), f64::from(b));
    path_sample(CURVE_SAMPLES * 2, |u| {
        let t = u * TAU;
        center + Vec2::new((a * t + PI / (2.0 * b)).sin(), (b * t).sin()).rotate(turn) * (radius_pt * FRAC_1_SQRT_2)
    })
}

pub fn golden_spiral(center: Vec2, radius_pt: f64, turns: f64, turn: f64) -> Vec<Vec2> {
    let growth = PHI.ln() / (PI / 2.0);
    path_sample((turns * SPIROGRAPH_SAMPLES_PER_TURN as f64) as usize, |u| {
        let theta = u * turns * TAU;
        center + Vec2::from_angle(turn - turns * TAU + theta) * (radius_pt * (growth * (theta - turns * TAU)).exp())
    })
}

pub fn polygon(center: Vec2, radius_pt: f64, sides: u32, turn: f64) -> Vec<Vec2> {
    (0..sides).map(|k| center + Vec2::from_angle(turn + TAU * f64::from(k) / f64::from(sides)) * radius_pt).collect()
}

pub fn pentagrams(center: Vec2, radius_pt: f64, depth: u32, turn: f64) -> Vec<Vec<Vec2>> {
    (0..depth).map(|level| polygon(center, radius_pt / PHI.powi(2 * level as i32), 5, turn + PI * f64::from(level))).collect()
}

pub fn seed_of_life(center: Vec2, radius_pt: f64, turn: f64) -> Vec<Vec2> {
    let mut centers = vec![center];
    centers.extend(polygon(center, radius_pt * 0.5, 6, turn));
    centers
}

pub fn butterfly(center: Vec2, radius_pt: f64, heading: f64) -> (Vec<Vec2>, Vec<Vec2>) {
    let r = |t: f64| t.sin().exp() - 2.0 * (4.0 * t).cos() + ((2.0 * t - PI) / 24.0).sin().powi(5);
    let trace = |turns: f64, samples: usize| -> Vec<Vec2> {
        (0..=samples).map(|i| i as f64 / samples as f64 * TAU * turns).map(|t| Vec2::new(t.sin(), t.cos()) * r(t)).collect()
    };
    let veins = trace(BUTTERFLY_VEIN_TURNS, BUTTERFLY_SAMPLES * BUTTERFLY_VEIN_TURNS as usize);
    let widest = veins.iter().map(|p| p.length()).fold(0.0, f64::max);
    let place = |points: Vec<Vec2>| points.into_iter().map(|p| center + p.rotate(heading - PI / 2.0) * (radius_pt / widest)).collect();
    (place(trace(1.0, BUTTERFLY_SAMPLES)), place(veins))
}

fn convex_hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut hull: Vec<Vec2> = Vec::with_capacity(2 * sorted.len());
    for pass in 0..2 {
        let start = hull.len();
        for &p in &sorted {
            while hull.len() >= start + 2 && turn_cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
        if pass == 0 {
            sorted.reverse();
        }
    }
    hull
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solid {
    Tetrahedron,
    Cube,
    Octahedron,
    Dodecahedron,
    Icosahedron,
}

impl Solid {
    pub const ALL: [Self; 5] = [Self::Tetrahedron, Self::Cube, Self::Octahedron, Self::Dodecahedron, Self::Icosahedron];

    fn vertices(self) -> Vec<[f64; 3]> {
        let cyclic = |a: f64, b: f64| {
            let mut vertices = Vec::new();
            for sign_a in [-1.0, 1.0] {
                for sign_b in [-1.0, 1.0] {
                    vertices.extend([[0.0, sign_a * a, sign_b * b], [sign_a * a, sign_b * b, 0.0], [sign_b * b, 0.0, sign_a * a]]);
                }
            }
            vertices
        };
        let cube: Vec<[f64; 3]> = (0..8).map(|i| [1.0, 2.0, 4.0].map(|bit| if i & bit as i32 == 0 { -1.0 } else { 1.0 })).collect();
        match self {
            Self::Tetrahedron => cube.into_iter().filter(|v| v[0] * v[1] * v[2] > 0.0).collect(),
            Self::Cube => cube,
            Self::Octahedron => {
                (0..6).map(|i| std::array::from_fn(|axis| if axis == i / 2 { if i % 2 == 0 { -1.0 } else { 1.0 } } else { 0.0 })).collect()
            }
            Self::Dodecahedron => cube.into_iter().chain(cyclic(1.0 / PHI, PHI)).collect(),
            Self::Icosahedron => cyclic(1.0, PHI),
        }
    }
}

pub fn solid_project(solid: Solid, center: Vec2, radius_pt: f64, yaw: f64, pitch: f64) -> (Vec<([Vec2; 2], f64)>, Vec<Vec2>) {
    let vertices = solid.vertices();
    let reach = vertices.iter().map(|v| v.iter().map(|c| c * c).sum::<f64>().sqrt()).fold(0.0, f64::max);
    let turned: Vec<[f64; 3]> = vertices
        .iter()
        .map(|&[x, y, z]| {
            let (x, z) = (x * yaw.cos() + z * yaw.sin(), -x * yaw.sin() + z * yaw.cos());
            let (y, z) = (y * pitch.cos() - z * pitch.sin(), y * pitch.sin() + z * pitch.cos());
            [x / reach, y / reach, z / reach]
        })
        .collect();
    let flat: Vec<Vec2> = turned.iter().map(|v| center + Vec2::new(v[0], v[1]) * radius_pt).collect();
    let distance = |a: usize, b: usize| (0..3).map(|c| (turned[a][c] - turned[b][c]).powi(2)).sum::<f64>().sqrt();
    let count = turned.len();
    let pairs = || (0..count).flat_map(move |a| (a + 1..count).map(move |b| (a, b)));
    let edge_length = pairs().map(|(a, b)| distance(a, b)).fold(f64::INFINITY, f64::min);
    let edges = pairs()
        .filter(|&(a, b)| distance(a, b) < edge_length * SOLID_EDGE_TOLERANCE)
        .map(|(a, b)| ([flat[a], flat[b]], f64::midpoint(turned[a][2], turned[b][2])))
        .collect();
    (edges, convex_hull(&flat))
}

pub fn pebbles(rng: &mut Rng, base: Vec2, half_width_pt: f64, height_pt: f64, cell_pt: f64) -> Vec<(Vec<Vec2>, f64)> {
    let inside = |p: Vec2, slack: f64| {
        let (u, v) = ((p.x - base.x) / half_width_pt, (p.y - base.y) / height_pt);
        v >= 0.0 && u * u + v * v <= slack * slack
    };
    let columns = (2.0 * half_width_pt / cell_pt).ceil() as i32 + 2;
    let rows = (height_pt.abs() / (cell_pt * SQRT3_HALF)).ceil() as i32 + 2;
    let mut sites = Vec::with_capacity(((columns + 2) * (rows + 2)) as usize);
    for j in -1..=rows {
        for i in -1..=columns {
            let stagger = if j % 2 == 0 { 0.0 } else { 0.5 };
            let p = Vec2::new(
                base.x - half_width_pt + (f64::from(i) + stagger) * cell_pt,
                base.y + f64::from(j) * cell_pt * SQRT3_HALF * height_pt.signum(),
            );
            sites.push(p + Vec2::new(rng.jitter(), rng.jitter()) * (cell_pt * PEBBLE_JITTER));
        }
    }
    voronoi(&sites)
        .map_or_else(Vec::new, |diagram| diagram.cells)
        .into_iter()
        .filter(|(site, cell)| inside(sites[*site], 1.0) && cell.iter().all(|&c| inside(c, PEBBLE_RIM_KEEP)))
        .map(|(site, cell)| {
            let middle = centroid(&cell);
            let pebble = cell.iter().map(|&c| middle + (c - middle) * PEBBLE_SHRINK).collect();
            (pebble, ((sites[site].y - base.y) / height_pt).clamp(0.0, 1.0))
        })
        .collect()
}
