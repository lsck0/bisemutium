#ifndef BISEMUTIUM_H
#define BISEMUTIUM_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

enum {
    BSM_VERSION = 4,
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
size_t         bsm_recipe_check(const char *recipe, char *message, size_t message_size);
BSM_Painting  *bsm_page_render(const BSM_PageSpec *spec);
const uint8_t *bsm_painting_get_content(const BSM_Painting *painting, size_t *size_bytes);
void           bsm_painting_destroy(BSM_Painting *painting);

#ifdef __cplusplus
}
#endif

#endif
