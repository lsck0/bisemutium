use std::{
    ffi::{CStr, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
};

use crate::{
    geometry::{Rect, Vec2},
    page::{PageSpec, Placement, page_render},
    recipe::Recipe,
};

pub const BSM_VERSION: u32 = 4;
pub const BSM_PLACEMENT_BANNER: u32 = 1;
pub const BSM_PLACEMENT_SPRIG: u32 = 2;
pub const BSM_PLACEMENT_MEADOW: u32 = 3;
pub const BSM_PLACEMENT_DIVIDER: u32 = 4;
const PAPER_EXTENT_MAX_PT: f64 = 16_383.99;

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct BSM_Placement {
    pub kind: u32,
    pub area: Rect,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct BSM_PageSpec {
    pub width_pt: f64,
    pub height_pt: f64,
    pub text_block: Rect,
    pub ink: *const Rect,
    pub ink_count: usize,
    pub placements: *const BSM_Placement,
    pub placement_count: usize,
    pub seed: u64,
    pub recipe: *const c_char,
    pub density: f64,
}

#[allow(non_camel_case_types)]
pub struct BSM_Painting {
    content: Vec<u8>,
}

#[unsafe(no_mangle)]
pub const extern "C" fn bsm_version() -> u32 {
    BSM_VERSION
}

/// # Safety
/// `recipe` is null or NUL-terminated.
unsafe fn recipe_read(recipe: *const c_char) -> Result<Recipe, String> {
    if recipe.is_null() {
        return Ok(Recipe::default());
    }
    let text = unsafe { CStr::from_ptr(recipe) }.to_str().map_err(|_| "recipe is not UTF-8".to_owned())?;
    Recipe::parse(text)
}

/// # Safety
/// `recipe` is null or NUL-terminated; `message` is valid for `message_size` bytes, or null with 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_recipe_check(recipe: *const c_char, message: *mut c_char, message_size: usize) -> usize {
    let Err(reason) = (unsafe { recipe_read(recipe) }) else { return 0 };
    if message_size > 0 && !message.is_null() {
        let count = reason.len().min(message_size - 1);
        unsafe {
            std::ptr::copy_nonoverlapping(reason.as_ptr().cast::<c_char>(), message, count);
            *message.add(count) = 0;
        }
    }
    reason.len() + 1
}

fn placement_from(placement: &BSM_Placement, paper: Rect) -> Result<Option<Placement>, ()> {
    let area = placement.area.intersect(paper);
    if !placement.area.is_proper() {
        return Err(());
    }
    if !area.is_proper() {
        return Ok(None);
    }
    Ok(match placement.kind {
        BSM_PLACEMENT_BANNER => Some(Placement::Banner(area)),
        BSM_PLACEMENT_SPRIG => Some(Placement::Sprig {
            center: Vec2::new(f64::midpoint(area.x0_pt, area.x1_pt), f64::midpoint(area.y0_pt, area.y1_pt)),
            radius_pt: 0.5 * (area.x1_pt - area.x0_pt).min(area.y1_pt - area.y0_pt),
        }),
        BSM_PLACEMENT_MEADOW => Some(Placement::Meadow(area)),
        BSM_PLACEMENT_DIVIDER => Some(Placement::Divider(area)),
        _ => return Err(()),
    })
}

/// # Safety
/// `items` is valid for `count` elements, or null with 0.
const unsafe fn slice_read<'a, T>(items: *const T, count: usize) -> Option<&'a [T]> {
    match (items.is_null(), count) {
        (_, 0) => Some(&[]),
        (true, _) => None,
        (false, _) => Some(unsafe { std::slice::from_raw_parts(items, count) }),
    }
}

/// # Safety
/// `spec` is null or valid: `ink` and `placements` hold their counts (or are null with 0), `recipe` is null or
/// NUL-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_page_render(spec: *const BSM_PageSpec) -> *mut BSM_Painting {
    let Some(spec) = (unsafe { spec.as_ref() }) else { return std::ptr::null_mut() };
    let paper = Rect { x0_pt: 0.0, y0_pt: 0.0, x1_pt: spec.width_pt, y1_pt: spec.height_pt };
    if !(paper.is_proper() && spec.width_pt.max(spec.height_pt) <= PAPER_EXTENT_MAX_PT && spec.density.is_finite()) {
        return std::ptr::null_mut();
    }
    let (ink, placements, recipe) =
        unsafe { (slice_read(spec.ink, spec.ink_count), slice_read(spec.placements, spec.placement_count), recipe_read(spec.recipe)) };
    let (Some(ink), Some(placements), Ok(recipe)) = (ink, placements, recipe) else { return std::ptr::null_mut() };
    let Ok(placements) = placements.iter().filter_map(|p| placement_from(p, paper).transpose()).collect::<Result<Vec<_>, ()>>() else {
        return std::ptr::null_mut();
    };
    let page = PageSpec {
        width_pt: spec.width_pt,
        height_pt: spec.height_pt,
        text_block: spec.text_block,
        ink,
        placements: &placements,
        seed: spec.seed,
        recipe: &recipe,
        density: spec.density.clamp(0.0, 1.0),
    };
    catch_unwind(AssertUnwindSafe(|| page_render(&page).finish()))
        .map_or(std::ptr::null_mut(), |content| Box::into_raw(Box::new(BSM_Painting { content })))
}

/// # Safety
/// `painting` comes from `bsm_page_render` and is not destroyed; `size_bytes` is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_painting_get_content(painting: *const BSM_Painting, size_bytes: *mut usize) -> *const u8 {
    unsafe {
        let painting = &*painting;
        *size_bytes = painting.content.len();
        painting.content.as_ptr()
    }
}

/// # Safety
/// `painting` is null or comes from `bsm_page_render` and is destroyed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_painting_destroy(painting: *mut BSM_Painting) {
    if !painting.is_null() {
        drop(unsafe { Box::from_raw(painting) });
    }
}
