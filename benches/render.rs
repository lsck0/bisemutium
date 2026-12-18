//! Times page renders: every generator on a decorated page and as a full-page fill, and the presets.
//!
//! Prints per page the best time over the rounds, the one least disturbed by other load, and the size of the content
//! stream, which TeX then compresses: both cost a `LuaLaTeX` run. `cargo bench -- <filter>` runs the cases whose name
//! contains the filter.

use std::{hint::black_box, time::Instant};

use bisemutium::{
    carrier,
    geometry::Rect,
    motif,
    ornament::{self, Place},
    recipe::{PRESETS, Recipe},
    scene::{PageSpec, Placement, page_render},
};

const A4_PT: (f64, f64) = (597.5, 845.0);
const SEEDS: u64 = 8;
const ROUNDS: usize = 7;

fn decorated(recipe: &Recipe, seed: u64) -> usize {
    let text_block = Rect { x0_pt: 90.0, y0_pt: 120.0, x1_pt: 507.0, y1_pt: 760.0 };
    let ink = [Rect { x0_pt: 90.0, y0_pt: 600.0, x1_pt: 400.0, y1_pt: 640.0 }, Rect { x0_pt: 90.0, y0_pt: 330.0, x1_pt: 507.0, y1_pt: 560.0 }];
    let placements = [
        Placement { place: Place::Banner, area: Rect { x0_pt: 30.0, y0_pt: 594.0, x1_pt: 567.0, y1_pt: 825.0 } },
        Placement { place: Place::Sprig, area: Rect { x0_pt: 483.0, y0_pt: 608.0, x1_pt: 507.0, y1_pt: 632.0 } },
        Placement { place: Place::Divider, area: Rect { x0_pt: 90.0, y0_pt: 570.0, x1_pt: 507.0, y1_pt: 595.0 } },
        Placement { place: Place::Meadow, area: Rect { x0_pt: 65.0, y0_pt: 108.0, x1_pt: 532.0, y1_pt: 308.0 } },
    ];
    let spec = PageSpec { width_pt: A4_PT.0, height_pt: A4_PT.1, text_block, ink: &ink, placements: &placements, seed, recipe, density: 0.0 };
    page_render(&spec).finish().len()
}

fn filled(recipe: &Recipe, seed: u64) -> usize {
    let text_block = Rect { x0_pt: 90.0, y0_pt: 120.0, x1_pt: 507.0, y1_pt: 760.0 };
    let ink = [Rect { x0_pt: 90.0, y0_pt: 400.0, x1_pt: 507.0, y1_pt: 760.0 }];
    let spec = PageSpec { width_pt: A4_PT.0, height_pt: A4_PT.1, text_block, ink: &ink, placements: &[], seed, recipe, density: 1.0 };
    page_render(&spec).finish().len()
}

type Render = fn(&Recipe, u64) -> usize;

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-')).unwrap_or_default();
    let mut cases: Vec<(String, String, Render)> = Vec::new();
    for (name, _) in motif::ALL {
        cases.push((format!("decorated motif={name}"), format!("motif={name}"), decorated));
        cases.push((format!("filled motif={name}"), format!("motif={name}"), filled));
    }
    for (name, _) in carrier::ALL {
        cases.push((format!("decorated carrier={name}"), format!("motif=knot;carrier={name};ornament=none"), decorated));
    }
    for (name, _) in ornament::ALL {
        cases.push((format!("decorated ornament={name}"), format!("motif=knot;ornament={name}"), decorated));
    }
    for (name, _) in PRESETS {
        cases.push((format!("decorated preset={name}"), format!("preset={name}"), decorated));
    }
    let (mut total_ms, mut total_kb) = (0.0, 0.0);
    for (name, text, render) in cases.iter().filter(|c| c.0.contains(&filter)) {
        let recipe = Recipe::parse(text).expect("bench recipes are valid");
        let kb = (0..SEEDS).map(|seed| render(&recipe, seed)).sum::<usize>() as f64 / SEEDS as f64 / 1000.0;
        let mut rounds_ms: Vec<f64> = (0..ROUNDS)
            .map(|_| {
                let start = Instant::now();
                let mut bytes = 0;
                for seed in 0..SEEDS {
                    bytes += black_box(render(&recipe, seed));
                }
                black_box(bytes);
                start.elapsed().as_secs_f64() * 1000.0 / SEEDS as f64
            })
            .collect();
        rounds_ms.sort_by(f64::total_cmp);
        let best_ms = rounds_ms[0];
        total_ms += best_ms;
        total_kb += kb;
        println!("{best_ms:9.3} ms {kb:8.1} kB  {name}");
    }
    println!("{total_ms:9.3} ms {total_kb:8.1} kB  total");
}
