use std::{
    ffi::{CStr, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
};

use crate::{
    geometry::Rect,
    ornament::Place,
    recipe::Recipe,
    scene::{PageSpec, Placement, page_render},
};

pub const BSM_VERSION: u32 = 5;
/// TeX's `\maxdimen`, which also bounds the cell grid of a page
const PAPER_EXTENT_MAX_PT: f64 = 16_383.99;
/// the C declarations, NUL-terminated so `bsm_header` can hand them out: a caller needs only the library
const HEADER: &str = concat!(include_str!("../include/bisemutium.h"), "\0");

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

#[unsafe(no_mangle)]
pub const extern "C" fn bsm_header() -> *const c_char {
    HEADER.as_ptr().cast()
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

/// Writes the canonical form of `recipe`, every key spelled out, into `text` and returns 0.
///
/// For an invalid recipe, or a canonical form longer than `text` holds, writes why, cut to fit, and returns -1.
///
/// # Safety
/// `recipe` is null or NUL-terminated; `text` is valid for `text_size` bytes, or null with 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_recipe_normalize(recipe: *const c_char, text: *mut c_char, text_size: usize) -> i32 {
    let normalized = catch_unwind(|| unsafe { recipe_read(recipe) }.map(|recipe| recipe.to_string()));
    let (status, written) = match normalized {
        Ok(Ok(canonical)) if canonical.len() < text_size => (0, canonical),
        Ok(Ok(canonical)) => (-1, format!("the canonical recipe needs {} bytes, the buffer holds {text_size}", canonical.len() + 1)),
        Ok(Err(reason)) => (-1, reason),
        Err(_) => (-1, "recipe normalization panicked".to_owned()),
    };
    if text_size > 0 && !text.is_null() {
        let count = written.len().min(text_size - 1);
        unsafe {
            std::ptr::copy_nonoverlapping(written.as_ptr().cast::<c_char>(), text, count);
            *text.add(count) = 0;
        }
    }
    status
}

/// the placement cut to the paper, `None` when it lies off the paper; an unknown kind or an improper area is an error
fn placement_from(placement: &BSM_Placement, paper: Rect) -> Result<Option<Placement>, ()> {
    let place = Place::ALL.into_iter().find(|&place| place as u32 == placement.kind).ok_or(())?;
    if !placement.area.is_proper() {
        return Err(());
    }
    let area = placement.area.intersect(paper);
    Ok(area.is_proper().then_some(Placement { place, area }))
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
/// See `bsm_page_render`.
unsafe fn page_render_checked(spec: *const BSM_PageSpec) -> Option<Vec<u8>> {
    let spec = unsafe { spec.as_ref() }?;
    let paper = Rect { x0_pt: 0.0, y0_pt: 0.0, x1_pt: spec.width_pt, y1_pt: spec.height_pt };
    if !(paper.is_proper() && spec.width_pt.max(spec.height_pt) <= PAPER_EXTENT_MAX_PT && spec.density.is_finite()) {
        return None;
    }
    let ink = unsafe { slice_read(spec.ink, spec.ink_count) }?;
    let placements = unsafe { slice_read(spec.placements, spec.placement_count) }?;
    let recipe = unsafe { recipe_read(spec.recipe) }.ok()?;
    let placements: Vec<Placement> =
        placements.iter().filter_map(|placement| placement_from(placement, paper).transpose()).collect::<Result<_, ()>>().ok()?;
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
    Some(page_render(&page).finish())
}

/// Renders a page into PDF content-stream operators, or returns null for an invalid spec or recipe.
///
/// # Safety
/// `spec` is null or valid: `ink` and `placements` hold their counts (or are null with 0), `recipe` is null or
/// NUL-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_page_render(spec: *const BSM_PageSpec) -> *mut BSM_Painting {
    match catch_unwind(AssertUnwindSafe(|| unsafe { page_render_checked(spec) })) {
        Ok(Some(content)) => Box::into_raw(Box::new(BSM_Painting { content })),
        Ok(None) | Err(_) => std::ptr::null_mut(),
    }
}

/// The content stays valid until `bsm_painting_destroy`; a null `painting` gives null and size 0.
///
/// # Safety
/// `painting` is null or comes from `bsm_page_render` and is not destroyed; `size_bytes` is valid for a write.
#[unsafe(no_mangle)]
pub const unsafe extern "C" fn bsm_painting_get_content(painting: *const BSM_Painting, size_bytes: *mut usize) -> *const u8 {
    let Some(painting) = (unsafe { painting.as_ref() }) else {
        unsafe { size_bytes.write(0) };
        return std::ptr::null();
    };
    unsafe { size_bytes.write(painting.content.len()) };
    painting.content.as_ptr()
}

/// # Safety
/// `painting` is null or comes from `bsm_page_render` and is destroyed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bsm_painting_destroy(painting: *mut BSM_Painting) {
    if !painting.is_null() {
        drop(unsafe { Box::from_raw(painting) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header_declares(name: &str, value: u32) -> bool {
        HEADER.lines().any(|line| line.split_whitespace().eq([name, "=", &format!("{value},")]))
    }

    #[test]
    fn header_matches_the_library() {
        assert!(header_declares("BSM_VERSION", BSM_VERSION), "include/bisemutium.h and abi.rs disagree on the version");
        for place in Place::ALL {
            let name = format!("BSM_PLACEMENT_{}", format!("{place:?}").to_uppercase());
            assert!(header_declares(&name, place as u32), "{name} in include/bisemutium.h disagrees with ornament::Place");
        }
        for function in ["bsm_version", "bsm_header", "bsm_recipe_normalize", "bsm_page_render", "bsm_painting_get_content", "bsm_painting_destroy"] {
            assert!(HEADER.contains(&format!("{function}(")), "{function} is not declared in include/bisemutium.h");
        }
    }

    #[test]
    fn normalize_refuses_to_cut_the_canonical_recipe() {
        let mut text = [0 as c_char; 16];
        let status = unsafe { bsm_recipe_normalize(c"motif=knot".as_ptr(), text.as_mut_ptr(), text.len()) };
        let reason = unsafe { CStr::from_ptr(text.as_ptr()) }.to_str().expect("reasons are UTF-8");
        assert_eq!((status, reason), (-1, "the canonical r"));
    }
}
