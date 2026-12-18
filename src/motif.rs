use crate::{
    color::{Rgb, jewel_color, oxide_color},
    geometry::Vec2,
    pdf::Painter,
    rng::Rng,
    scene::CELL_PT,
    space::Space,
};

include!(concat!(env!("OUT_DIR"), "/motif.rs"));

const INK: Rgb = Rgb(0.015, 0.025, 0.07);
pub const PAPER: Rgb = Rgb(1.0, 1.0, 1.0);
pub const GOLD: Rgb = Rgb(0.571, 0.342, 0.051);
pub const SLATE: Rgb = Rgb(0.107, 0.126, 0.147);
pub const HAIRLINE_PT: f64 = 0.3;
const OXIDE_NM: (f64, f64) = (30.0, 230.0);
const SPOT_GAP_PT: f64 = 2.0;
const SPOT_SCAN_STRIDE: usize = 2;
const SPOT_SHRINK_MIN: f64 = 0.55;
const SPOT_RADIUS_DEFAULT_PT: (f64, f64) = (8.0, 80.0);
const PATCH_WAVELENGTH_PT: (f64, f64) = (140.0, 320.0);
const PATCH_WAVES: usize = 6;
const CDF_TANH_SCALE: f64 = 0.797_884_560_802_865_4;
const CDF_TANH_CUBIC: f64 = 0.044_715;
const PATCH_EDGE: f64 = 0.12;
const PATCH_CELL_PT: f64 = 8.0;
const FIELD_DISC_RADIUS_MIN_PT: f64 = 42.0;
const SCATTER_SPACING_MIN_PT: f64 = 6.5;
const SCATTER_SPACING_MAX_PT: f64 = 24.0;
const SCATTER_SPACING_REACH_PT: f64 = 70.0;
const SCATTER_DARTS_PER_AREA_PT2: f64 = 1.0 / 12.0;
const SCATTER_DARTS_MAX: usize = 40_000;

/// A motif implements `draw`, `fill` or both, as each defaults to the other.
///
/// `draw` draws one in a disc, by default filling the disc, scaled up first when it is too small to show the pattern.
/// `fill` fills free space, by default packing it with discs.
pub trait Motif: Sync {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let virtual_pt = radius_pt.max(FIELD_DISC_RADIUS_MIN_PT);
        let scale = radius_pt / virtual_pt;
        let size_pt = 2.0 * (virtual_pt + CELL_PT);
        let local_center = Vec2::new(size_pt * 0.5, size_pt * 0.5);
        let mut local = Space::create(size_pt, size_pt, CELL_PT);
        local.disc_open(local_center, virtual_pt);
        local.distance_update();
        painter.transform_push(scale, center - local_center * scale, 1.0 / scale.sqrt());
        self.fill(painter, &mut local, rng, 1.0);
        painter.transform_pop();
    }

    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let (radius_min_pt, radius_max_pt) = self.spot_radius_pt();
        for (center, radius_pt) in spots_pack(space, rng, radius_min_pt, radius_max_pt, density) {
            self.draw(painter, rng, center, radius_pt);
        }
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        SPOT_RADIUS_DEFAULT_PT
    }

    fn standing_height(&self) -> Option<f64> {
        None
    }
}

pub fn ink(oxide_nm: f64, fade: f64) -> Rgb {
    INK.mix(oxide_color(oxide_nm), 0.6).mix(PAPER, fade.clamp(0.0, 1.0))
}

fn oxide_line(oxide_nm: f64) -> Rgb {
    oxide_color(oxide_nm).scale(0.8)
}

fn oxide_nm_pick(rng: &mut Rng) -> f64 {
    rng.range_of(OXIDE_NM)
}

pub fn tint(oxide_nm: f64, fade: f64) -> Rgb {
    PAPER.mix(jewel_color(oxide_nm), 0.98 * (1.0 - fade.clamp(0.0, 1.0)))
}

/// How a field motif colours a point: the oxide hue drifts across the page, and the colour fades where the free space
/// around the point narrows and toward the edge of its patch.
struct Shading {
    drift_nm_per_pt: (f64, f64),
    fade_reach_pt: f64,
    fade_max: f64,
}

impl Shading {
    fn oxide_nm(&self, base_nm: f64, p: Vec2) -> f64 {
        base_nm + p.x * self.drift_nm_per_pt.0 + p.y * self.drift_nm_per_pt.1
    }

    fn fade(&self, space: &Space, patches: &Patches, p: Vec2) -> f64 {
        ((1.0 - (space.clearance(p) / self.fade_reach_pt).clamp(0.0, 1.0)) * self.fade_max).max(patches.fade(p))
    }
}

struct Patches {
    columns: usize,
    rows: usize,
    levels: Vec<f32>,
    threshold: f64,
}

impl Patches {
    fn create(rng: &mut Rng, density: f64, space: &Space) -> Self {
        let waves: [(Vec2, f64); PATCH_WAVES] = std::array::from_fn(|_| {
            let wavelength_pt = rng.range_of(PATCH_WAVELENGTH_PT);
            (Vec2::from_angle(rng.range(0.0, std::f64::consts::TAU)) * (std::f64::consts::TAU / wavelength_pt), rng.range(0.0, std::f64::consts::TAU))
        });
        let threshold = density.clamp(0.0, 1.0);
        if threshold >= 1.0 {
            return Self { columns: 0, rows: 0, levels: Vec::new(), threshold };
        }
        let columns = (space.width_pt() / PATCH_CELL_PT).ceil() as usize + 2;
        let rows = (space.height_pt() / PATCH_CELL_PT).ceil() as usize + 2;
        let mut levels = Vec::with_capacity(columns * rows);
        let mut sums = vec![0.0f64; columns];
        for j in 0..rows {
            sums.fill(0.0);
            for (k, phase) in &waves {
                let start = k.y * j as f64 * PATCH_CELL_PT + phase;
                let (step_sin, step_cos) = (k.x * PATCH_CELL_PT).sin_cos();
                let (mut s, mut c) = start.sin_cos();
                for sum in &mut sums {
                    *sum += s;
                    (s, c) = (s * step_cos + c * step_sin, c * step_cos - s * step_sin);
                }
            }
            levels.extend(sums.iter().map(|&sum| {
                let z = sum / (PATCH_WAVES as f64 / 2.0).sqrt();
                f64::midpoint(1.0, (CDF_TANH_SCALE * (z + CDF_TANH_CUBIC * z * z * z)).tanh()) as f32
            }));
        }
        Self { columns, rows, levels, threshold }
    }

    fn level(&self, point: Vec2) -> f64 {
        debug_assert!(self.threshold < 1.0, "a full density keeps everything and has no levels");
        let column = (point.x / PATCH_CELL_PT).clamp(0.0, (self.columns - 2) as f64);
        let row = (point.y / PATCH_CELL_PT).clamp(0.0, (self.rows - 2) as f64);
        let at = row as usize * self.columns + column as usize;
        let (across, up) = (column.fract() as f32, row.fract() as f32);
        let (low_left, low_right) = (self.levels[at], self.levels[at + 1]);
        let (high_left, high_right) = (self.levels[at + self.columns], self.levels[at + self.columns + 1]);
        let low = low_left + (low_right - low_left) * across;
        let high = high_left + (high_right - high_left) * across;
        f64::from(low + (high - low) * up)
    }

    fn keeps(&self, p: Vec2) -> bool {
        self.threshold >= 1.0 || self.level(p) < self.threshold
    }

    fn fade(&self, p: Vec2) -> f64 {
        if self.threshold >= 1.0 {
            return 0.0;
        }
        ((self.level(p) - (self.threshold - PATCH_EDGE)) / PATCH_EDGE).clamp(0.0, 1.0)
    }
}

pub fn spots_pack(space: &mut Space, rng: &mut Rng, radius_min_pt: f64, radius_max_pt: f64, density: f64) -> Vec<(Vec2, f64)> {
    let patches = Patches::create(rng, density, space);
    let room_min = radius_min_pt + SPOT_GAP_PT;
    let mut buckets: Vec<Vec<usize>> = Vec::new();
    for j in (0..space.rows).step_by(SPOT_SCAN_STRIDE) {
        for i in (0..space.columns).step_by(SPOT_SCAN_STRIDE) {
            let cell = j * space.columns + i;
            if space.clearance_cell(cell) >= room_min && patches.keeps(space.cell_center(i, j)) {
                let distance = space.distance_cell(cell) as usize;
                if buckets.len() <= distance {
                    buckets.resize_with(distance + 1, Vec::new);
                }
                buckets[distance].push(cell);
            }
        }
    }
    let mut spots = Vec::new();
    let mut level = buckets.len();
    while level > 0 {
        let Some(cell) = buckets[level - 1].pop() else {
            level -= 1;
            continue;
        };
        let current = space.distance_cell(cell) as usize;
        if current < level - 1 {
            if space.clearance_cell(cell) >= room_min {
                buckets[current].push(cell);
            }
            continue;
        }
        let clearance_pt = space.clearance_cell(cell);
        let room_pt = clearance_pt - SPOT_GAP_PT;
        if room_pt < radius_min_pt {
            break;
        }
        let radius_pt = (room_pt.min(radius_max_pt) * rng.range(SPOT_SHRINK_MIN, 1.0)).max(radius_min_pt);
        let center = space.cell_center(cell % space.columns, cell / space.columns);
        space.disc_block(center, radius_pt + SPOT_GAP_PT, clearance_pt + space.cell_pt);
        spots.push((center, radius_pt));
    }
    spots
}

fn scatter_spacing(space: &Space, p: Vec2) -> f64 {
    SCATTER_SPACING_MIN_PT + (SCATTER_SPACING_MAX_PT - SCATTER_SPACING_MIN_PT) * (space.clearance(p) / SCATTER_SPACING_REACH_PT).min(1.0)
}

/// points spread over the free space, closer where it is narrow, with the patches that thinned them
fn points_scatter(space: &Space, rng: &mut Rng, density: f64) -> (Vec<Vec2>, Patches) {
    let columns = (space.width_pt() / SCATTER_SPACING_MAX_PT) as usize + 3;
    let rows = (space.height_pt() / SCATTER_SPACING_MAX_PT) as usize + 3;
    let bucket = |p: Vec2| ((p.y / SCATTER_SPACING_MAX_PT) as usize + 1) * columns + (p.x / SCATTER_SPACING_MAX_PT) as usize + 1;
    let darts = ((space.free_area_pt2() * SCATTER_DARTS_PER_AREA_PT2) as usize).min(SCATTER_DARTS_MAX);
    let patches = Patches::create(rng, density, space);
    let mut points: Vec<Vec2> = Vec::new();
    let mut grid: Vec<Vec<usize>> = vec![Vec::new(); columns * rows];
    for _ in 0..darts {
        let p = Vec2::new(rng.range(0.0, space.width_pt()), rng.range(0.0, space.height_pt()));
        if !space.is_free(p) || !patches.keeps(p) {
            continue;
        }
        let spacing_pt = scatter_spacing(space, p);
        let at = bucket(p);
        let crowded = [at - columns, at, at + columns]
            .into_iter()
            .flat_map(|row| &grid[row - 1..=row + 1])
            .flatten()
            .any(|&i| (points[i] - p).length() < spacing_pt);
        if !crowded {
            grid[at].push(points.len());
            points.push(p);
        }
    }
    (points, patches)
}
