use std::f64::consts::TAU;

use super::{HAIRLINE_PT, Motif, oxide_line, oxide_nm_pick};
use crate::{
    geometry::Vec2,
    pdf::{Batch, Painter},
    rng::Rng,
};

const STEP_MIN_PT: f64 = 1.1;
const SEGMENTS_MAX: usize = 9000;
const GENERATIONS_MAX: usize = 14;
const CHUNKS: usize = 36;
const OXIDE_SPAN_NM: f64 = 190.0;
const STROKE_WIDTH_PT: f64 = HAIRLINE_PT * 1.2;

struct Grammar {
    axiom: &'static [u8],
    rules: [(u8, &'static [u8]); 2],
    angle_deg: f64,
}

const GRAMMARS: [Grammar; 5] = [
    Grammar { axiom: b"FX", rules: [(b'X', b"X+YF+"), (b'Y', b"-FX-Y")], angle_deg: 90.0 },
    Grammar { axiom: b"A", rules: [(b'A', b"+BF-AFA-FB+"), (b'B', b"-AF+BFB+FA-")], angle_deg: 90.0 },
    Grammar { axiom: b"A", rules: [(b'A', b"A-B--B+A++AA+B-"), (b'B', b"+A-BB--B-A++A+B")], angle_deg: 60.0 },
    Grammar { axiom: b"F--F--F", rules: [(b'F', b"F+F--F+F"), (0, b"")], angle_deg: 60.0 },
    Grammar { axiom: b"A", rules: [(b'A', b"B-A-B"), (b'B', b"A+B+A")], angle_deg: 60.0 },
];

fn expand(word: &[u8], grammar: &Grammar) -> Vec<u8> {
    let mut next = Vec::with_capacity(word.len() * 4);
    for &symbol in word {
        match grammar.rules.iter().find(|r| r.0 == symbol) {
            Some(&(_, replacement)) => next.extend_from_slice(replacement),
            None => next.push(symbol),
        }
    }
    next
}

fn trace(word: &[u8], angle_rad: f64) -> Vec<Vec2> {
    let (mut at, mut heading) = (Vec2::new(0.0, 0.0), 0.0f64);
    let mut points = vec![at];
    for &symbol in word {
        match symbol {
            b'+' => heading += angle_rad,
            b'-' => heading -= angle_rad,
            b'F' | b'A' | b'B' => {
                at = at + Vec2::from_angle(heading);
                points.push(at);
            }
            _ => {}
        }
    }
    points
}

fn bounds(points: &[Vec2]) -> (Vec2, f64) {
    let (mut low, mut high) = (points[0], points[0]);
    for p in points {
        low = Vec2::new(low.x.min(p.x), low.y.min(p.y));
        high = Vec2::new(high.x.max(p.x), high.y.max(p.y));
    }
    let middle = (low + high) * 0.5;
    (middle, points.iter().map(|&p| (p - middle).length()).fold(0.0, f64::max))
}

pub struct Curve;

pub const MOTIF: &dyn Motif = &Curve;

impl Motif for Curve {
    fn draw(&self, painter: &mut Painter, rng: &mut Rng, center: Vec2, radius_pt: f64) {
        let grammar = &GRAMMARS[rng.index(0, GRAMMARS.len())];
        let angle_rad = grammar.angle_deg.to_radians();
        let mut word = grammar.axiom.to_vec();
        let mut points = trace(&word, angle_rad);
        for _ in 0..GENERATIONS_MAX {
            let next_word = expand(&word, grammar);
            let next = trace(&next_word, angle_rad);
            if next.len() > SEGMENTS_MAX || radius_pt / bounds(&next).1 < STEP_MIN_PT {
                break;
            }
            (word, points) = (next_word, next);
        }
        let (middle, extent) = bounds(&points);
        let scale = radius_pt / extent.max(1.0);
        let turn_rad = rng.range(0.0, TAU);
        let placed: Vec<Vec2> = points.iter().map(|&p| center + (p - middle).rotate(turn_rad) * scale).collect();
        let oxide_nm = oxide_nm_pick(rng);
        let chunk = placed.len().div_ceil(CHUNKS).max(2);
        let mut lines = Batch::default();
        let mut start = 0;
        while start + 1 < placed.len() {
            let end = (start + chunk).min(placed.len() - 1);
            let along = start as f64 / placed.len() as f64;
            lines.polyline_add(oxide_line(oxide_nm + along * OXIDE_SPAN_NM), STROKE_WIDTH_PT, &placed[start..=end]);
            start = end;
        }
        lines.stroke(painter);
    }

    fn spot_radius_pt(&self) -> (f64, f64) {
        (12.0, 90.0)
    }
}
