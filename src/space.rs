use crate::geometry::{Rect, Vec2};

const CHAMFER_AXIAL: u16 = 3;
const CHAMFER_DIAGONAL: u16 = 4;
const DISTANCE_CAP_CELLS: u16 = 48;
const DISTANCE_CAP: u16 = DISTANCE_CAP_CELLS * CHAMFER_AXIAL;

/// One chamfer step from the row above or below: each inner cell takes the nearer of itself and its three neighbours there.
fn chamfer_from_neighbor_row(row: &mut [u16], neighbor: &[u16]) {
    let columns = row.len();
    let straight = &neighbor[1..columns - 1];
    let (before, after) = (&neighbor[..columns - 2], &neighbor[2..columns]);
    for (((cell, &straight), &before), &after) in row[1..columns - 1].iter_mut().zip(straight).zip(before).zip(after) {
        *cell = (*cell).min(straight + CHAMFER_AXIAL).min(before.min(after) + CHAMFER_DIAGONAL);
    }
}

pub struct Space {
    pub cell_pt: f64,
    pub columns: usize,
    pub rows: usize,
    blocked: Vec<bool>,
    distance: Vec<u16>,
}

impl Space {
    pub fn create(width_pt: f64, height_pt: f64, cell_pt: f64) -> Self {
        let columns = (width_pt / cell_pt).ceil() as usize;
        let rows = (height_pt / cell_pt).ceil() as usize;
        Self { cell_pt, columns, rows, blocked: vec![true; columns * rows], distance: vec![0; columns * rows] }
    }

    fn cell_range(&self, rect: Rect) -> (usize, usize, usize, usize) {
        let to_cell = |v: f64, limit: usize, round: fn(f64) -> f64| (round(v / self.cell_pt).max(0.0) as usize).min(limit);
        let (i0, j0) = (to_cell(rect.x0_pt, self.columns, f64::floor), to_cell(rect.y0_pt, self.rows, f64::floor));
        (i0, j0, to_cell(rect.x1_pt, self.columns, f64::ceil).max(i0), to_cell(rect.y1_pt, self.rows, f64::ceil).max(j0))
    }

    fn rect_set(&mut self, rect: Rect, blocked: bool) {
        let (i0, j0, i1, j1) = self.cell_range(rect);
        for j in j0..j1 {
            self.blocked[j * self.columns + i0..j * self.columns + i1].fill(blocked);
        }
    }

    pub fn open(&mut self, rect: Rect) {
        self.rect_set(rect, false);
    }

    pub fn block(&mut self, rect: Rect) {
        self.rect_set(rect, true);
    }

    pub fn disc_open(&mut self, center: Vec2, radius_pt: f64) {
        let (i0, j0, i1, j1) = self.cell_range(Rect::around(center, radius_pt));
        for j in j0..j1 {
            for i in i0..i1 {
                if (self.cell_center(i, j) - center).length() <= radius_pt {
                    self.blocked[j * self.columns + i] = false;
                }
            }
        }
    }

    pub fn disc_block(&mut self, center: Vec2, radius_pt: f64, reach_pt: f64) {
        let reach_pt = radius_pt + reach_pt.min(f64::from(DISTANCE_CAP_CELLS) * self.cell_pt);
        let (i0, j0, i1, j1) = self.cell_range(Rect::around(center, reach_pt));
        let units_per_pt = (f64::from(CHAMFER_AXIAL) / self.cell_pt) as f32;
        let radius = radius_pt as f32;
        let dx2: Vec<f32> = (i0..i1)
            .map(|i| {
                let dx = ((i as f64 + 0.5) * self.cell_pt - center.x) as f32;
                dx * dx
            })
            .collect();
        for j in j0..j1 {
            let dy = ((j as f64 + 0.5) * self.cell_pt - center.y) as f32;
            let dy2 = dy * dy;
            let row = j * self.columns;
            let distances = &mut self.distance[row + i0..row + i1];
            let blocked = &mut self.blocked[row + i0..row + i1];
            for ((d, b), &dx2) in distances.iter_mut().zip(blocked.iter_mut()).zip(&dx2) {
                let gap = (dx2 + dy2).sqrt() - radius;
                *d = (*d).min((gap.max(0.0) * units_per_pt) as u16);
                *b |= gap <= 0.0;
            }
        }
    }

    pub fn cell_center(&self, i: usize, j: usize) -> Vec2 {
        Vec2::new((i as f64 + 0.5) * self.cell_pt, (j as f64 + 0.5) * self.cell_pt)
    }

    fn cell_at(&self, p: Vec2) -> Option<usize> {
        if p.x < 0.0 || p.y < 0.0 {
            return None;
        }
        let (i, j) = ((p.x / self.cell_pt) as usize, (p.y / self.cell_pt) as usize);
        (i < self.columns && j < self.rows).then(|| j * self.columns + i)
    }

    pub fn is_free(&self, p: Vec2) -> bool {
        self.cell_at(p).is_some_and(|c| !self.blocked[c])
    }

    pub fn distance_update(&mut self) {
        let (columns, rows) = (self.columns, self.rows);
        if columns < 3 || rows < 3 {
            self.distance.fill(0);
            return;
        }
        self.blocked[..columns].fill(true);
        self.blocked[(rows - 1) * columns..].fill(true);
        for j in 0..rows {
            self.blocked[j * columns] = true;
            self.blocked[j * columns + columns - 1] = true;
        }
        for (d, &b) in self.distance.iter_mut().zip(&self.blocked) {
            *d = if b { 0 } else { DISTANCE_CAP };
        }
        let d = &mut self.distance;
        for j in 1..rows - 1 {
            let (above, row) = d.split_at_mut(j * columns);
            let row = &mut row[..columns];
            chamfer_from_neighbor_row(row, &above[(j - 1) * columns..]);
            let mut left = row[0];
            for cell in &mut row[1..columns - 1] {
                left = (*cell).min(left + CHAMFER_AXIAL);
                *cell = left;
            }
        }
        for j in (1..rows - 1).rev() {
            let (row, below) = d.split_at_mut((j + 1) * columns);
            let row = &mut row[j * columns..];
            chamfer_from_neighbor_row(row, &below[..columns]);
            let mut right = row[columns - 1];
            for cell in row[1..columns - 1].iter_mut().rev() {
                right = (*cell).min(right + CHAMFER_AXIAL);
                *cell = right;
            }
        }
    }

    pub fn disc_is_free(&self, p: Vec2, radius_pt: f64) -> bool {
        let (i0, j0, i1, j1) = self.cell_range(Rect::around(p, radius_pt));
        if p.x - radius_pt < 0.0 || p.y - radius_pt < 0.0 || i1 >= self.columns || j1 >= self.rows {
            return false;
        }
        (j0..j1).all(|j| !self.blocked[j * self.columns + i0..j * self.columns + i1].contains(&true))
    }

    pub fn clearance(&self, p: Vec2) -> f64 {
        self.cell_at(p).map_or(0.0, |c| self.clearance_cell(c))
    }

    pub fn distance_cell(&self, cell: usize) -> u16 {
        self.distance[cell]
    }

    pub fn clearance_cell(&self, cell: usize) -> f64 {
        f64::from(self.distance[cell]) / f64::from(CHAMFER_AXIAL) * self.cell_pt
    }

    pub fn width_pt(&self) -> f64 {
        self.columns as f64 * self.cell_pt
    }

    pub fn height_pt(&self) -> f64 {
        self.rows as f64 * self.cell_pt
    }

    pub fn free_area_pt2(&self) -> f64 {
        self.blocked.iter().filter(|&&b| !b).count() as f64 * self.cell_pt * self.cell_pt
    }
}
