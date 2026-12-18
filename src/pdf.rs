use std::io::Write;

use crate::{
    color::Rgb,
    geometry::{Vec2, round_to_i64, signed_area},
};

const BP_PER_PT: f64 = 72.0 / 72.27;
const DIGITS_MAX: usize = 20;
const BEZIER_CIRCLE: f64 = 0.552_284_749_8;
const UNITS_PER_BP: f64 = 10.0;
const SIMPLIFY_TOLERANCE_PT: f64 = 0.1;
const SIMPLIFY_RUN_MAX: usize = 32;
const COLOR_LEVELS: f64 = 100.0;

pub struct Painter {
    content: Vec<u8>,
    fill_last: Option<[u16; 3]>,
    stroke_last: Option<[u16; 3]>,
    line_width_last: Option<i64>,
    width_scale: f64,
}

/// "00" to "99", so numbers are written two digits per division
const DIGIT_PAIRS: [u8; 200] = {
    let mut pairs = [0; 200];
    let mut i = 0;
    while i < 100 {
        pairs[2 * i] = b'0' + (i / 10) as u8;
        pairs[2 * i + 1] = b'0' + (i % 10) as u8;
        i += 1;
    }
    pairs
};

/// writes `value` in decimal so that it ends just before `at`, and returns where it starts
const fn digits_prepend(buffer: &mut [u8], mut at: usize, mut value: u64) -> usize {
    while value >= 100 {
        let pair = (value % 100) as usize * 2;
        value /= 100;
        at -= 2;
        buffer[at] = DIGIT_PAIRS[pair];
        buffer[at + 1] = DIGIT_PAIRS[pair + 1];
    }
    if value >= 10 {
        at -= 2;
        buffer[at] = DIGIT_PAIRS[value as usize * 2];
        buffer[at + 1] = DIGIT_PAIRS[value as usize * 2 + 1];
    } else {
        at -= 1;
        buffer[at] = b'0' + value as u8;
    }
    at
}

fn quantize(rgb: Rgb) -> [u16; 3] {
    rgb.to_srgb().map(|v| round_to_i64(v * COLOR_LEVELS) as u16)
}

fn color_key(rgb: Rgb) -> u64 {
    let [r, g, b] = quantize(rgb);
    u64::from(r) << 32 | u64::from(g) << 16 | u64::from(b)
}

#[derive(Clone, Copy)]
enum Shape {
    Polygon,
    Polyline,
    Circle,
}

#[derive(Clone, Copy)]
struct Item {
    /// fill or stroke colour, line width and outline colour: items with equal keys share one paint operator
    key: u128,
    rgb: Rgb,
    outline: Option<Rgb>,
    width_pt: f64,
    start: usize,
    count: usize,
    shape: Shape,
}

/// Shapes of one layer, painted grouped by colour so the stream sets each colour once.
///
/// A batch is filled or stroked as a whole, except its outlined polygons, which are filled and stroked in one operator.
/// Polygons are wound counterclockwise like circles, so overlaps in one nonzero fill never cancel to a hole.
#[derive(Default)]
pub struct Batch {
    items: Vec<Item>,
    points: Vec<Vec2>,
}

impl Batch {
    fn add(&mut self, rgb: Rgb, outline: Option<Rgb>, width_pt: f64, points: &[Vec2], shape: Shape) {
        let width_key = round_to_i64(width_pt * COLOR_LEVELS) as u128;
        let outline_key = outline.map_or(0, |o| u128::from(color_key(o)) + 1);
        let key = u128::from(color_key(rgb)) | width_key << 48 | outline_key << 80;
        let start = self.points.len();
        self.items.push(Item { key, rgb, outline, width_pt, start, count: points.len(), shape });
        self.points.extend_from_slice(points);
        if matches!(shape, Shape::Polygon) && signed_area(points) < 0.0 {
            self.points[start..].reverse();
        }
    }

    pub fn polygon_add(&mut self, rgb: Rgb, width_pt: f64, points: &[Vec2]) {
        self.add(rgb, None, width_pt, points, Shape::Polygon);
    }

    /// a polygon filled with `fill` and outlined with `line`, its points written once
    pub fn outlined_add(&mut self, fill: Rgb, line: Rgb, width_pt: f64, points: &[Vec2]) {
        self.add(fill, Some(line), width_pt, points, Shape::Polygon);
    }

    pub fn polyline_add(&mut self, rgb: Rgb, width_pt: f64, points: &[Vec2]) {
        self.add(rgb, None, width_pt, points, Shape::Polyline);
    }

    pub fn circle_add(&mut self, rgb: Rgb, width_pt: f64, center: Vec2, radius_pt: f64) {
        self.add(rgb, None, width_pt, &[center, Vec2::new(radius_pt, 0.0)], Shape::Circle);
    }

    fn paint(&mut self, painter: &mut Painter, stroke: bool) {
        self.items.sort_by_key(|item| item.key);
        let mut group: Option<&Item> = None;
        for item in &self.items {
            if group.is_none_or(|g| g.key != item.key) {
                if let Some(previous) = group {
                    painter.paint_operator(stroke, previous.outline.is_some());
                }
                if let Some(outline) = item.outline {
                    painter.line_width_set(item.width_pt);
                    painter.color_set(item.rgb, false);
                    painter.color_set(outline, true);
                } else {
                    if stroke {
                        painter.line_width_set(item.width_pt);
                    }
                    painter.color_set(item.rgb, stroke);
                }
                group = Some(item);
            }
            let points = &self.points[item.start..item.start + item.count];
            match item.shape {
                Shape::Polygon => painter.polygon_add(points),
                Shape::Polyline => painter.polyline_add(points),
                Shape::Circle => painter.circle_add(points[0], points[1].x),
            }
        }
        if let Some(last) = group {
            painter.paint_operator(stroke, last.outline.is_some());
        }
        self.items.clear();
        self.points.clear();
    }

    pub fn fill(&mut self, painter: &mut Painter) {
        self.paint(painter, false);
    }

    pub fn stroke(&mut self, painter: &mut Painter) {
        self.paint(painter, true);
    }
}

impl Painter {
    pub fn create() -> Self {
        let mut painter = Self { content: Vec::with_capacity(1 << 16), fill_last: None, stroke_last: None, line_width_last: None, width_scale: 1.0 };
        painter.content.extend_from_slice(b"q 0.1 0 0 0.1 0 0 cm 1 j 1 J\n");
        painter
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.content.extend_from_slice(b"Q\n");
        self.content
    }

    fn number(&mut self, value: f64) {
        let hundredths = round_to_i64(value * 100.0);
        if hundredths < 0 {
            self.content.push(b'-');
        }
        let magnitude = hundredths.unsigned_abs();
        let (whole, fraction) = (magnitude / 100, magnitude % 100);
        let mut digits = [0u8; DIGITS_MAX];
        let at = digits_prepend(&mut digits, DIGITS_MAX, whole);
        self.content.extend_from_slice(&digits[at..]);
        if fraction != 0 {
            self.content.push(b'.');
            self.content.push(b'0' + (fraction / 10) as u8);
            if fraction % 10 != 0 {
                self.content.push(b'0' + (fraction % 10) as u8);
            }
        }
        self.content.push(b' ');
    }

    fn point(&mut self, p: Vec2) {
        let mut buffer = [0u8; 2 * (DIGITS_MAX + 2)];
        let mut at = buffer.len();
        for value in [p.y, p.x] {
            at -= 1;
            buffer[at] = b' ';
            let units = round_to_i64(value * BP_PER_PT * UNITS_PER_BP);
            at = digits_prepend(&mut buffer, at, units.unsigned_abs());
            if units < 0 {
                at -= 1;
                buffer[at] = b'-';
            }
        }
        self.content.extend_from_slice(&buffer[at..]);
    }

    fn paint_operator(&mut self, stroke: bool, outlined: bool) {
        self.content.extend_from_slice(match (stroke, outlined) {
            (_, true) => b"B\n",
            (true, false) => b"S\n",
            (false, false) => b"f\n",
        });
    }

    fn color_set(&mut self, rgb: Rgb, stroke: bool) {
        let q = quantize(rgb);
        let last = if stroke { &mut self.stroke_last } else { &mut self.fill_last };
        if last.replace(q) == Some(q) {
            return;
        }
        for c in q {
            self.number(f64::from(c) / COLOR_LEVELS);
        }
        self.content.extend_from_slice(if stroke { b"RG\n" } else { b"rg\n" });
    }

    pub fn transform_push(&mut self, scale: f64, offset_pt: Vec2, width_scale: f64) {
        let x = offset_pt.x * BP_PER_PT * UNITS_PER_BP;
        let y = offset_pt.y * BP_PER_PT * UNITS_PER_BP;
        let _ = writeln!(self.content, "q {scale:.5} 0 0 {scale:.5} {x:.1} {y:.1} cm");
        self.width_scale = width_scale;
        self.line_width_last = None;
    }

    pub fn transform_pop(&mut self) {
        self.content.extend_from_slice(b"Q\n");
        self.width_scale = 1.0;
        self.fill_last = None;
        self.stroke_last = None;
        self.line_width_last = None;
    }

    fn line_width_set(&mut self, width_pt: f64) {
        let width_pt = width_pt * self.width_scale;
        let units = width_pt * BP_PER_PT * UNITS_PER_BP;
        let key = round_to_i64(units * 100.0);
        if self.line_width_last != Some(key) {
            self.number(units);
            self.content.extend_from_slice(b"w\n");
            self.line_width_last = Some(key);
        }
    }

    pub fn line_cap_set_butt(&mut self) {
        self.content.extend_from_slice(b"0 J\n");
    }

    pub fn line_cap_set_round(&mut self) {
        self.content.extend_from_slice(b"1 J\n");
    }

    fn polygon_add(&mut self, points: &[Vec2]) {
        self.polyline_add(points);
        self.content.extend_from_slice(b"h ");
    }

    fn polyline_add(&mut self, points: &[Vec2]) {
        let Some((&first, _)) = points.split_first() else { return };
        self.point(first);
        self.content.extend_from_slice(b"m ");
        let mut anchor = 0;
        for next in 2..points.len() {
            let (from, to) = (points[anchor], points[next]);
            let chord = to - from;
            let length2 = chord.x * chord.x + chord.y * chord.y;
            let near = |p: Vec2| {
                let offset = p - from;
                let along = offset.x * chord.x + offset.y * chord.y;
                let cross = offset.x * chord.y - offset.y * chord.x;
                if length2 <= f64::EPSILON {
                    return offset.x * offset.x + offset.y * offset.y <= SIMPLIFY_TOLERANCE_PT * SIMPLIFY_TOLERANCE_PT;
                }
                (0.0..=length2).contains(&along) && cross * cross <= SIMPLIFY_TOLERANCE_PT * SIMPLIFY_TOLERANCE_PT * length2
            };
            if next - anchor <= SIMPLIFY_RUN_MAX && points[anchor + 1..next].iter().all(|&p| near(p)) {
                continue;
            }
            anchor = next - 1;
            self.point(points[anchor]);
            self.content.extend_from_slice(b"l ");
        }
        if let Some(&last) = points.get(1..).and_then(<[Vec2]>::last) {
            self.point(last);
            self.content.extend_from_slice(b"l ");
        }
    }

    fn circle_add(&mut self, center: Vec2, radius_pt: f64) {
        let k = radius_pt * BEZIER_CIRCLE;
        let (x, y, r) = (center.x, center.y, radius_pt);
        self.point(Vec2::new(x + r, y));
        self.content.extend_from_slice(b"m ");
        let quarters = [
            [(x + r, y + k), (x + k, y + r), (x, y + r)],
            [(x - k, y + r), (x - r, y + k), (x - r, y)],
            [(x - r, y - k), (x - k, y - r), (x, y - r)],
            [(x + k, y - r), (x + r, y - k), (x + r, y)],
        ];
        for quarter in quarters {
            for (px, py) in quarter {
                self.point(Vec2::new(px, py));
            }
            self.content.extend_from_slice(b"c ");
        }
        self.content.extend_from_slice(b"h ");
    }
}
