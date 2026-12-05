use crate::{
    geometry::{Rect, Vec2},
    ornament::Place,
    pdf::Painter,
    recipe::Recipe,
    rng::Rng,
    scene,
    space::Space,
};

pub const CELL_PT: f64 = 2.0;
const PAPER_INSET_PT: f64 = 14.0;
const TEXT_PAD_PT: f64 = 5.0;

#[derive(Clone, Copy, Debug)]
pub enum Placement {
    Banner(Rect),
    Divider(Rect),
    Sprig { center: Vec2, radius_pt: f64 },
    Meadow(Rect),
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
    for (i, (center, radius_pt)) in crate::motif::spots_pack(space, rng, radius_min_pt, radius_max_pt, density).into_iter().enumerate() {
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
        match *placement {
            Placement::Banner(region) => scene::banner(&mut painter, &mut space, &mut placement_rng, spec.recipe, region, Place::Banner),
            Placement::Divider(region) => scene::banner(&mut painter, &mut space, &mut placement_rng, spec.recipe, region, Place::Divider),
            Placement::Sprig { center, radius_pt } => {
                scene::sprig(&mut painter, &mut space, &mut placement_rng, spec.recipe, sprig_index, center, radius_pt);
                sprig_index += 1;
            }
            Placement::Meadow(region) => {
                let region = region.intersect(paper_inner(spec));
                if region.is_proper() {
                    scene::meadow(&mut painter, &mut space, &mut placement_rng, spec.recipe, region);
                }
            }
        }
    }
    if spec.density > 0.0 {
        fill(&mut painter, &mut space, &mut rng.fork("fill"), spec.recipe, spec.density);
    }
    painter
}
