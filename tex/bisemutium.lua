local M = {
  seed = "1",
  density = 0,
  recipe = { motif = "hyperbolic", carrier = "vine" },
  banner = true,
  meadow = true,
  sprig = { section = true },
  sprig_radius_pt = 12,
}

local SP = 65536
local RUNNING = -1073741824
local ABI = 4
local PRESETS = {
  garden = { motif = "plant+snowflake", carrier = "vine", ornament = "ground+blooms+butterflies+snails+koch+fern+tendrils+stars+rule" },
  crystal = { motif = "bismuth+snowflake", carrier = "branch", ornament = "ground+blooms+solids+hopper+dendrite+stars+rule" },
  geometry = { motif = "apollonian+knot", carrier = "scroll", ornament = "blooms+solids+dragonflies+sierpinski+stars+rule" },
  tiling = { motif = "penrose+hyperbolic", carrier = "garland", ornament = "blooms+pendants+butterflies+koch+stars+rule" },
  curves = { motif = "trochoid+curve", carrier = "scroll", ornament = "blooms+butterflies+dragonflies+fern+tendrils+stars" },
}

local MARK_ID = 0x62736d
local MARKS = { banner = 1, sprig = 2, header = 3, meadow = 4, divider = 5 }
local BOXES = { [MARKS.header] = 1, [MARKS.meadow] = 3, [MARKS.divider] = 4 }

local GLYPH, RULE, HLIST, VLIST = node.id("glyph"), node.id("rule"), node.id("hlist"), node.id("vlist")
local GLUE, KERN, MATH, DISC = node.id("glue"), node.id("kern"), node.id("math"), node.id("disc")
local WHATSIT, USER_DEFINED = node.id("whatsit"), node.subtype("user_defined")

local ffi, lib

local function warn(message)
  texio.write_nl("term and log", "Package bisemutium Warning: " .. message .. ".")
  texio.write_nl("term and log", "")
end

local function first_existing(...)
  for i = 1, select("#", ...) do
    local path = select(i, ...)
    local file = path and io.open(path, "rb")
    if file then
      file:close()
      return path
    end
  end
end

local function library_load()
  local ok, loaded = pcall(require, "ffi")
  if not ok or not loaded then
    warn("no ffi, run lualatex with --shell-escape")
    return false
  end
  ffi = loaded
  local here = (kpse.find_file("bisemutium.lua", "tex") or ""):match("^(.*)/[^/]*$") or "."
  local library = first_existing(os.getenv("BISEMUTIUM_LIB"), here .. "/libbisemutium.so", here .. "/../.build/release/libbisemutium.so")
  local header = first_existing(here .. "/bisemutium.h", here .. "/../include/bisemutium.h")
  if not library or not header then
    warn((library and "bisemutium.h" or "libbisemutium.so") .. " not found near " .. here)
    return false
  end
  local file = io.open(header, "r")
  ffi.cdef((("\n" .. file:read("a")):gsub("#ifdef __cplusplus.-#endif", ""):gsub("\n#[^\n]*", "\n")))
  file:close()
  lib = ffi.load(library)
  if lib.bsm_version() ~= ABI then
    warn(library .. " has ABI " .. lib.bsm_version() .. ", need " .. ABI)
    return false
  end
  return true
end

local function library_ready()
  if lib == nil then
    lib = library_load() and lib or false
  end
  return lib
end

local function node_is_mark(n)
  return n.id == WHATSIT and n.subtype == USER_DEFINED and n.user_id == MARK_ID
end

local function ink_extent(ink, from)
  local extent
  for i = from, #ink do
    local r = ink[i]
    extent = extent and { math.min(extent[1], r[1]), math.min(extent[2], r[2]), math.max(extent[3], r[3]), math.max(extent[4], r[4]) }
      or { r[1], r[2], r[3], r[4] }
  end
  return extent
end

local vlist_walk

local function hlist_walk(box, cursor_x, baseline, page)
  local x0, x1, top, bottom
  for n in node.traverse(box.head) do
    local id = n.id
    if id == GLYPH or (id == RULE and n.width ~= RUNNING) then
      local height = (id == RULE and n.height == RUNNING) and box.height or n.height
      local depth = (id == RULE and n.depth == RUNNING) and box.depth or n.depth
      x0 = math.min(x0 or cursor_x, cursor_x)
      x1 = math.max(x1 or cursor_x, cursor_x + n.width)
      top = math.min(top or baseline - height, baseline - height)
      bottom = math.max(bottom or baseline + depth, baseline + depth)
      cursor_x = cursor_x + n.width
    elseif id == HLIST then
      if n.head then
        hlist_walk(n, cursor_x, baseline + n.shift, page)
      end
      cursor_x = cursor_x + n.width
    elseif id == VLIST then
      if n.head then
        vlist_walk(n, cursor_x, baseline + n.shift - n.height, page)
      end
      cursor_x = cursor_x + n.width
    elseif id == GLUE then
      cursor_x = cursor_x + node.effective_glue(n, box)
    elseif id == KERN then
      cursor_x = cursor_x + n.kern
    elseif id == MATH then
      cursor_x = cursor_x + (n.surround or 0)
    elseif id == DISC and n.replace then
      cursor_x = cursor_x + node.dimensions(n.replace)
    elseif node_is_mark(n) then
      page.marks[#page.marks + 1] = { value = n.value, x = cursor_x, y = baseline }
    end
  end
  if x0 then
    page.ink[#page.ink + 1] = { x0, top, x1, bottom }
  end
end

vlist_walk = function(box, x, cursor_y, page)
  for n in node.traverse(box.head) do
    local id = n.id
    if id == HLIST then
      cursor_y = cursor_y + n.height
      if n.head then
        local ink_from, marks_from = #page.ink + 1, #page.marks + 1
        hlist_walk(n, x + n.shift, cursor_y, page)
        local line = ink_extent(page.ink, ink_from)
        for i = marks_from, #page.marks do
          page.marks[i].line = page.marks[i].line or line
        end
      end
      cursor_y = cursor_y + n.depth
    elseif id == VLIST then
      if n.head then
        vlist_walk(n, x + n.shift, cursor_y, page)
      end
      cursor_y = cursor_y + n.height + n.depth
    elseif id == RULE then
      local height = n.height == RUNNING and 0 or n.height
      local depth = n.depth == RUNNING and 0 or n.depth
      if n.width ~= RUNNING and height + depth > 0 then
        page.ink[#page.ink + 1] = { x, cursor_y, x + n.width, cursor_y + height + depth }
      end
      cursor_y = cursor_y + height + depth
    elseif id == GLUE then
      cursor_y = cursor_y + node.effective_glue(n, box)
    elseif id == KERN then
      cursor_y = cursor_y + n.kern
    elseif node_is_mark(n) then
      page.marks[#page.marks + 1] = { value = n.value, x = x, y = cursor_y }
    end
  end
end

local function page_measure(box_register)
  local box = tex.box[box_register]
  local page = { ink = {}, marks = {} }
  if not box then
    return page
  end
  local x, y = 4736286 + tex.hoffset, 4736286 + tex.voffset
  if box.id == VLIST then
    vlist_walk(box, x, y, page)
  else
    hlist_walk(box, x, y + box.height, page)
  end
  return page
end

local snapshots = {}
local snapshot_current
local snapshot_shipped
local marks_written = {}

local function recipe_to_text(settings)
  local parts = {}
  for _, key in ipairs({ "motif", "carrier", "ornament" }) do
    if settings.recipe[key] then
      parts[#parts + 1] = key .. "=" .. settings.recipe[key]
    end
  end
  return table.concat(parts, ";")
end

local function settings_current()
  return { recipe = recipe_to_text(M), density = M.density, meadow = M.meadow }
end

local function snapshot_take()
  if not snapshot_current then
    snapshots[#snapshots + 1] = settings_current()
    snapshot_current = #snapshots
  end
  return snapshot_current
end

local function mark_snapshot(mark)
  return marks_written[mark.value // 16].snapshot
end

function M.mark(kind_name, width_sp, height_sp)
  marks_written[#marks_written + 1] = { snapshot = snapshot_take(), width = width_sp, height = height_sp }
  local n = node.new("whatsit", "user_defined")
  n.user_id, n.type, n.value = MARK_ID, string.byte("d"), MARKS[kind_name] + 16 * #marks_written
  node.write(n)
end

function M.heading(level)
  if M.sprig[level] then
    M.mark("sprig")
  end
end

function M.chapter()
  if M.banner then
    M.mark("banner")
  end
end

local function name_set(value)
  local set = {}
  if value ~= "none" then
    for name in value:gmatch("[^+]+") do
      set[name] = true
    end
  end
  return set
end

function M.setup(text)
  local recipe_changed = false
  for key, value in text:gmatch("([%w_]+)%s*=%s*([^,]+)") do
    value = value:gsub("%s+$", "")
    if key == "preset" then
      local preset = PRESETS[value]
      if preset then
        for recipe_key, recipe_value in pairs(preset) do
          M.recipe[recipe_key] = recipe_value
        end
        recipe_changed = true
      else
        local names = {}
        for name in pairs(PRESETS) do
          names[#names + 1] = name
        end
        table.sort(names)
        warn("unknown preset " .. value .. ", try " .. table.concat(names, " "))
      end
    elseif key == "seed" then
      M.seed = value
    elseif key == "density" then
      M.density = tonumber(value) or M.density
    elseif key == "motif" or key == "carrier" or key == "ornament" then
      M.recipe[key] = value
      recipe_changed = true
    elseif key == "banner" then
      M.banner = value ~= "none"
    elseif key == "meadow" then
      M.meadow = value ~= "none"
    elseif key == "sprig" then
      M.sprig = name_set(value)
    elseif key == "sprigsize" then
      local size_pt = tonumber((value:gsub("pt$", "")))
      if size_pt and size_pt > 0 then
        M.sprig_radius_pt = size_pt / 2
      else
        warn("bad sprigsize " .. value)
      end
    else
      warn("unknown key " .. key)
    end
  end
  snapshot_current = nil
  if recipe_changed and library_ready() then
    local message = ffi.new("char[512]")
    if lib.bsm_recipe_check(recipe_to_text(M), message, 512) ~= 0 then
      warn(ffi.string(message))
    end
  end
end

local function page_seed(page_number)
  local base = M.seed == "random" and os.time() or (tonumber(M.seed) or 1)
  return base * 7919 + page_number * 104729
end

local function page_placements(page, shipout, settings)
  local placements = {}
  local function add(kind, x0, y0, x1, y1)
    placements[#placements + 1] = { kind, x0, y0, x1, y1 }
  end
  local meadow_placed = false
  local width_pt, height_pt, text_x1_pt = shipout.width / SP, shipout.height / SP, shipout.text_x1 / SP
  for _, mark in ipairs(page.marks) do
    local kind = mark.value % 16
    local written = marks_written[mark.value // 16]
    if BOXES[kind] and written then
      local side_pt = kind == MARKS.meadow and 25 or 0
      local x0, y1 = mark.x / SP, height_pt - mark.y / SP
      local x1, y0 = x0 + written.width / SP, y1 - written.height / SP
      add(BOXES[kind], x0 - side_pt, y0, x1 + side_pt, y1)
      meadow_placed = meadow_placed or kind == MARKS.meadow
    elseif kind == MARKS.banner then
      local title_bottom_sp
      for _, r in ipairs(page.ink) do
        if r[4] <= mark.y and (not title_bottom_sp or r[4] > title_bottom_sp) then
          title_bottom_sp = r[4]
        end
      end
      if title_bottom_sp then
        add(1, 30, height_pt - title_bottom_sp / SP - 6, width_pt - 30, height_pt - 20)
      end
    elseif kind == MARKS.sprig and mark.line then
      local radius_pt = M.sprig_radius_pt
      local center_x_pt = text_x1_pt - radius_pt
      local center_y_pt = height_pt - (mark.line[2] + mark.line[4]) / 2 / SP
      if mark.line[3] / SP < center_x_pt - radius_pt - 24 then
        add(2, center_x_pt - radius_pt, center_y_pt - radius_pt, center_x_pt + radius_pt, center_y_pt + radius_pt)
      end
    end
  end
  if settings.meadow and not meadow_placed then
    local foot_sp = shipout.height - shipout.text_y0
    local last_sp
    for _, r in ipairs(page.ink) do
      if r[2] < foot_sp and (not last_sp or r[4] > last_sp) then
        last_sp = r[4]
      end
    end
    if last_sp and (foot_sp - last_sp) / SP >= 90 then
      local y0 = shipout.text_y0 / SP - 12
      local y1 = math.min((shipout.height - last_sp) / SP - 14, y0 + 200)
      add(3, shipout.text_x0 / SP - 25, y0, text_x1_pt + 25, y1)
    end
  end
  return placements
end

function M.page(shipout)
  if not library_ready() then
    return
  end
  local page = page_measure(shipout.box)
  local height = shipout.height
  local rects = ffi.new("BSM_Rect[?]", math.max(#page.ink, 1))
  for i, r in ipairs(page.ink) do
    local rect = rects[i - 1]
    rect.x0_pt, rect.x1_pt = r[1] / SP, r[3] / SP
    rect.y0_pt, rect.y1_pt = (height - r[4]) / SP, (height - r[2]) / SP
  end
  local first = page.marks[1] and mark_snapshot(page.marks[1]) or snapshot_shipped
  local settings = first and snapshots[first] or settings_current()
  if page.marks[#page.marks] then
    snapshot_shipped = mark_snapshot(page.marks[#page.marks])
  end
  local placements = page_placements(page, shipout, settings)
  if #placements == 0 and settings.density <= 0 then
    return
  end
  local areas = ffi.new("BSM_Placement[?]", math.max(#placements, 1))
  for i, p in ipairs(placements) do
    local area = areas[i - 1]
    area.kind, area.area.x0_pt, area.area.y0_pt, area.area.x1_pt, area.area.y1_pt = p[1], p[2], p[3], p[4], p[5]
  end
  local spec = ffi.new("BSM_PageSpec")
  spec.width_pt, spec.height_pt = shipout.width / SP, height / SP
  spec.text_block.x0_pt, spec.text_block.x1_pt = shipout.text_x0 / SP, shipout.text_x1 / SP
  spec.text_block.y0_pt, spec.text_block.y1_pt = shipout.text_y0 / SP, shipout.text_y1 / SP
  spec.ink, spec.ink_count = rects, #page.ink
  spec.placements, spec.placement_count = areas, #placements
  local recipe = settings.recipe
  spec.seed, spec.density, spec.recipe = page_seed(shipout.page), settings.density, recipe
  local painting = lib.bsm_page_render(spec)
  if painting == nil then
    return warn("page " .. shipout.page .. " failed with recipe " .. recipe)
  end
  local size_bytes = ffi.new("size_t[1]")
  local content = lib.bsm_painting_get_content(painting, size_bytes)
  local literal = node.new("whatsit", "pdf_literal")
  literal.mode = 0
  literal.data = ffi.string(content, size_bytes[0])
  lib.bsm_painting_destroy(painting)
  node.write(literal)
end

return M
