use super::{HAIRLINE_PT, Motif, Snowflake, ink, oxide_nm_pick, spots_pack};
use crate::{
    geometry::{SQRT3_HALF, Vec2, round_to_i64},
    pdf::{Batch, Painter},
    rng::Rng,
    space::Space,
};

const PARTICLES_PER_PT: f64 = 4.5;
const PARTICLES_MIN: usize = 40;
const PARTICLES_MAX: usize = 480;
const SPOT_RADIUS_PT: (f64, f64) = (9.0, 75.0);
const SHADES: usize = 32;
const EXTENT_PER_SQRT_PARTICLE: f64 = 3.2;
const GRID_RADIUS_MIN: i32 = 24;
const NEIGHBOURS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
const LAUNCH_MARGIN: f64 = 3.0;
const JUMP_MARGIN: f64 = 2.0;
const RELAUNCH_FACTOR: f64 = 2.0;
const OXIDE_PER_RADIUS_NM: f64 = 3.0;
const TIP_FADE: f64 = 0.3;
const STROKE_WIDTH_PT: f64 = HAIRLINE_PT * 1.3;
const EMPTY: u32 = 0;
/// a walker that wanders this long is dropped, and a flake launches at most this many walkers per particle, about ten
/// times what the slowest flake needs, which bounds a flake's time for any seed
const WALK_STEPS_MAX: u32 = 20_000;
const LAUNCHES_PER_PARTICLE_MAX: usize = 16;

fn to_plane((a, b): (i32, i32)) -> Vec2 {
    Vec2::new(f64::from(a) + 0.5 * f64::from(b), f64::from(b) * SQRT3_HALF)
}

fn norm_squared((a, b): (i32, i32)) -> f64 {
    let (a, b) = (f64::from(a), f64::from(b));
    a * (a + b) + b * b
}

fn from_plane(p: Vec2) -> (i32, i32) {
    let b = round_to_i64(p.y / SQRT3_HALF) as i32;
    (round_to_i64(p.x - 0.5 * f64::from(b)) as i32, b)
}

fn images((a, b): (i32, i32)) -> [(i32, i32); 12] {
    let c = -a - b;
    let rotations = [(a, b), (-b, -c), (c, a), (-a, -b), (b, c), (-c, -a)];
    let mut out = [(0, 0); 12];
    for (i, &(x, y)) in rotations.iter().enumerate() {
        out[2 * i] = (x, y);
        out[2 * i + 1] = (y, x);
    }
    out
}

struct Lattice {
    radius: i32,
    width: i32,
    parent: Vec<u32>,
    sticky: Vec<bool>,
    sites: Vec<usize>,
}

impl Lattice {
    fn create(radius: i32) -> Self {
        let width = 2 * radius + 1;
        let cells = (width * width) as usize;
        Self { radius, width, parent: vec![EMPTY; cells], sticky: vec![false; cells], sites: Vec::new() }
    }

    fn reset(&mut self) {
        for &i in &self.sites {
            self.parent[i] = EMPTY;
            let site = self.site(i);
            for (da, db) in NEIGHBOURS {
                if let Some(n) = self.index((site.0 + da, site.1 + db)) {
                    self.sticky[n] = false;
                }
            }
        }
        self.sites.clear();
    }

    fn index(&self, (a, b): (i32, i32)) -> Option<usize> {
        let (x, y) = (a + self.radius, b + self.radius);
        (x >= 0 && y >= 0 && x < self.width && y < self.width).then(|| (y * self.width + x) as usize)
    }

    const fn site(&self, index: usize) -> (i32, i32) {
        let width = self.width as usize;
        ((index % width) as i32 - self.radius, (index / width) as i32 - self.radius)
    }

    fn occupied(&self, site: (i32, i32)) -> bool {
        self.index(site).is_some_and(|i| self.parent[i] != EMPTY)
    }

    fn chains(&self) -> Vec<Vec<usize>> {
        let mut bonds: Vec<(usize, usize)> =
            self.sites.iter().map(|&child| (self.parent[child] as usize - 1, child)).filter(|&(parent, child)| parent != child).collect();
        bonds.sort_unstable();
        let children = |node: usize| {
            let start = bonds.partition_point(|&(p, _)| p < node);
            let end = bonds.partition_point(|&(p, _)| p <= node);
            &bonds[start..end]
        };
        let root = self.index((0, 0)).expect("the lattice holds its origin");
        let mut chains = Vec::new();
        let mut starts: Vec<(usize, usize)> = children(root).to_vec();
        while let Some((from, first)) = starts.pop() {
            let mut chain = vec![from, first];
            let mut node = first;
            loop {
                let kids = children(node);
                let Some((&(_, next), rest)) = kids.split_first() else { break };
                starts.extend_from_slice(rest);
                node = next;
                chain.push(node);
            }
            chains.push(chain);
        }
        chains
    }

    fn attach(&mut self, site: (i32, i32), anchor: (i32, i32)) {
        if let (Some(i), Some(a)) = (self.index(site), self.index(anchor))
            && self.parent[i] == EMPTY
        {
            self.parent[i] = a as u32 + 1;
            self.sites.push(i);
            for (da, db) in NEIGHBOURS {
                if let Some(n) = self.index((site.0 + da, site.1 + db)) {
                    self.sticky[n] = true;
                }
            }
        }
    }
}

fn particle_count(radius_pt: f64) -> usize {
    ((radius_pt * PARTICLES_PER_PT) as usize).clamp(PARTICLES_MIN, PARTICLES_MAX)
}

fn grid_radius(particles: usize) -> i32 {
    ((particles as f64).sqrt() * EXTENT_PER_SQRT_PARTICLE * RELAUNCH_FACTOR) as i32 + GRID_RADIUS_MIN
}

fn flake_grow(painter: &mut Painter, rng: &mut Rng, lattice: &mut Lattice, center: Vec2, radius_pt: f64) {
    let particles = particle_count(radius_pt);
    let grid_radius = grid_radius(particles).min(lattice.radius);
    lattice.attach((0, 0), (0, 0));
    let limit = f64::from(grid_radius) / RELAUNCH_FACTOR - LAUNCH_MARGIN;
    let mut extent: f64 = 1.0;
    let mut stuck = 0;
    'grow: for _ in 0..particles * LAUNCHES_PER_PARTICLE_MAX {
        if stuck == particles || extent >= limit {
            break;
        }
        let launch = extent + LAUNCH_MARGIN;
        let relaunch_squared = (launch * RELAUNCH_FACTOR).powi(2);
        let near_squared = launch * launch;
        let mut site = from_plane(Vec2::from_angle(rng.range(0.0, std::f64::consts::TAU)) * launch);
        for _ in 0..WALK_STEPS_MAX {
            let distance_squared = norm_squared(site);
            if distance_squared > relaunch_squared {
                continue 'grow;
            }
            if distance_squared > near_squared {
                let position = to_plane(site);
                let distance = distance_squared.sqrt();
                site = from_plane(position + Vec2::from_angle(rng.range(0.0, std::f64::consts::TAU)) * (distance - extent - JUMP_MARGIN));
                continue;
            }
            let Some(index) = lattice.index(site) else { continue 'grow };
            if lattice.sticky[index] {
                if lattice.parent[index] == EMPTY
                    && let Some(anchor) = NEIGHBOURS.iter().map(|(da, db)| (site.0 + da, site.1 + db)).find(|&n| lattice.occupied(n))
                {
                    for (image, anchor_image) in images(site).into_iter().zip(images(anchor)) {
                        lattice.attach(image, anchor_image);
                    }
                    extent = extent.max(norm_squared(site).sqrt());
                    stuck += 1;
                }
                continue 'grow;
            }
            let (da, db) = NEIGHBOURS[rng.index(0, NEIGHBOURS.len())];
            site = (site.0 + da, site.1 + db);
        }
    }

    let scale = radius_pt / extent;
    let oxide_nm = oxide_nm_pick(rng);
    let shades: [_; SHADES] = std::array::from_fn(|k| {
        let along = k as f64 / (SHADES - 1) as f64;
        ink(oxide_nm + along * extent * OXIDE_PER_RADIUS_NM, along * TIP_FADE)
    });
    let mut lines = Batch::default();
    let mut points = Vec::new();
    for chain in lattice.chains() {
        let start = (norm_squared(lattice.site(chain[0])).sqrt() / extent).min(1.0);
        points.clear();
        points.extend(chain.iter().map(|&i| center + to_plane(lattice.site(i)) * scale));
        lines.polyline_add(shades[(start * (SHADES - 1) as f64) as usize], STROKE_WIDTH_PT, &points);
    }
    lines.stroke(painter);
}

impl Motif for Snowflake {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let mut lattice = Lattice::create(grid_radius(particle_count(radius_pt)));
        flake_grow(painter, rng, &mut lattice, center, radius_pt);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        SPOT_RADIUS_PT
    }

    fn fill(&self, painter: &mut Painter, space: &mut Space, rng: &mut Rng, density: f64) {
        let spots = spots_pack(space, rng, SPOT_RADIUS_PT.0, SPOT_RADIUS_PT.1, density);
        let Some(largest) = spots.iter().map(|s| s.1).reduce(f64::max) else { return };
        let mut lattice = Lattice::create(grid_radius(particle_count(largest)));
        for (center, radius_pt) in spots {
            flake_grow(painter, rng, &mut lattice, center, radius_pt);
            lattice.reset();
        }
    }
}
