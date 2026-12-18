/* bisemutium: procedural ornaments for a page, rendered as PDF content-stream operators.
 *
 * Lengths are TeX points, y up from the bottom-left corner of the paper. A page renders in one call:
 *
 *     BSM_PageSpec spec = {.width_pt = 597.5, .height_pt = 845.0, .seed = 1, .recipe = "preset=garden", .density = 0.3};
 *     BSM_Painting *painting = bsm_page_render(&spec);
 *     size_t size_bytes;
 *     const uint8_t *content = bsm_painting_get_content(painting, &size_bytes);
 *     ... copy the content into the page stream ...
 *     bsm_painting_destroy(painting);
 *
 * bsm_page_render returns NULL for an invalid spec or recipe; bsm_recipe_normalize says why a recipe is invalid. The
 * content belongs to the painting and lives until bsm_painting_destroy. A caller checks bsm_version against
 * BSM_VERSION before use; bsm_header returns this file, so the library alone is enough to bind it. */

#ifndef BISEMUTIUM_H
#define BISEMUTIUM_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

enum {
    BSM_VERSION = 5,
};

enum {
    BSM_PLACEMENT_BANNER  = 1,
    BSM_PLACEMENT_SPRIG   = 2,
    BSM_PLACEMENT_MEADOW  = 3,
    BSM_PLACEMENT_DIVIDER = 4,
};

typedef struct BSM_Rect {
    double x0_pt;
    double y0_pt;
    double x1_pt;
    double y1_pt;
} BSM_Rect;

typedef struct BSM_Placement {
    uint32_t kind;
    BSM_Rect area;
} BSM_Placement;

typedef struct BSM_PageSpec {
    double               width_pt;
    double               height_pt;
    BSM_Rect             text_block;
    const BSM_Rect      *ink;
    size_t               ink_count;
    const BSM_Placement *placements;
    size_t               placement_count;
    uint64_t             seed;
    const char          *recipe;
    double               density;
} BSM_PageSpec;

typedef struct BSM_Painting BSM_Painting;

uint32_t       bsm_version(void);
const char    *bsm_header(void);
int32_t        bsm_recipe_normalize(const char *recipe, char *text, size_t text_size);
BSM_Painting  *bsm_page_render(const BSM_PageSpec *spec);
const uint8_t *bsm_painting_get_content(const BSM_Painting *painting, size_t *size_bytes);
void           bsm_painting_destroy(BSM_Painting *painting);

#ifdef __cplusplus
}
#endif

#endif
