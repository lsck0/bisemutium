-- bisemutium's LuaLaTeX side: it reads the keys, finds the headings and the empty parts of each shipped page, and asks
-- the library to grow ornaments there. The library owns the recipe (motif, carrier, ornament, focal, preset), this file
-- owns everything about the page.

local M = {}

local SP = 65536
local RUNNING = -1073741824
local UNSET = -0x7FFFFFFF
local ABI = 5
local MESSAGE_BYTES = 4096
local SYSTEM_LIBRARY = "bisemutium"
-- BISEMUTIUM_TRACE logs every placement, for the tests
local TRACE = os.getenv("BISEMUTIUM_TRACE") ~= nil

-- where decorations go on a page, in pt
local LAYOUT = {
  banner_side = 30, -- a banner keeps this far from the paper's left and right edge
  banner_top = 20, -- and from its top
  banner_below = 6, -- and reaches this far below the heading's last line
  sprig_room = 24, -- a sprig needs this much room between the heading's text and itself
  meadow_side = 25, -- a meadow reaches this far past the text block on each side
  meadow_foot = 12, -- and this far under it
  meadow_gap = 14, -- and stays this far under the last line
  meadow_max = 200, -- and is at most this tall
}

-- the keys \bisemutiumsetup knows besides the recipe's, with their defaults
local settings = {
  recipe = "",
  seed = 1,
  density = 0,
  on = true,
  banner = { chapter = true },
  sprig = { section = true },
  sprig_radius_pt = 12,
  meadow = true,
  meadow_min_pt = 90,
}
local RECIPE_KEYS = { motif = true, carrier = true, ornament = true, focal = true, preset = true }
local HEADING_LEVELS = "part chapter section subsection subsubsection paragraph subparagraph"

local MARK_ID = 0x62736d
local MARKS = { banner = 1, sprig = 2, header = 3, meadow = 4, divider = 5, switch = 6 }
local PLACEMENT = { banner = 1, sprig = 2, meadow = 3, divider = 4 }
local PLACEMENT_NAMES = { "banner", "sprig", "meadow", "divider" }
local BOXES = { [MARKS.header] = PLACEMENT.banner, [MARKS.meadow] = PLACEMENT.meadow, [MARKS.divider] = PLACEMENT.divider }

local GLYPH, RULE, HLIST, VLIST = node.id("glyph"), node.id("rule"), node.id("hlist"), node.id("vlist")
local GLUE, KERN, MATH, DISC = node.id("glue"), node.id("kern"), node.id("math"), node.id("disc")
local WHATSIT, USER_DEFINED = node.id("whatsit"), node.subtype("user_defined")
local PDF_SAVE, PDF_RESTORE, PDF_SETMATRIX = node.subtype("pdf_save"), node.subtype("pdf_restore"), node.subtype("pdf_setmatrix")

local ffi, lib

local function warn(message)
  texio.write_nl("term and log", "Package bisemutium Warning: " .. message .. ".")
  texio.write_nl("term and log", "")
end

-- the library ------------------------------------------------------------------------------------------------------

local function library_file()
  if os.name == "windows" then
    return "bisemutium.dll"
  elseif os.name == "macosx" then
    return "libbisemutium.dylib"
  end
  return "libbisemutium.so"
end

local function file_exists(path)
  local file = path and io.open(path, "rb")
  if file then
    file:close()
  end
  return file ~= nil
end

-- BISEMUTIUM_LIB alone when it is set, else beside this file (a texmf tree or a checkout's tex/), then a checkout's
-- release build, then the system's library path
local function library_candidates()
  local chosen = os.getenv("BISEMUTIUM_LIB")
  if chosen and chosen ~= "" then
    return { chosen }
  end
  local here = (kpse.find_file("bisemutium.lua", "tex") or ""):match("^(.*)/[^/]*$") or "."
  local file = library_file()
  local candidates = {}
  for _, path in ipairs({ here .. "/" .. file, here .. "/../.build/release/" .. file }) do
    if file_exists(path) then
      candidates[#candidates + 1] = path
    end
  end
  candidates[#candidates + 1] = SYSTEM_LIBRARY
  return candidates
end

-- the library carries its own header, so a library is all bisemutium needs next to this file; the version is checked
-- first, since ffi declares a header's types once and for good
local function library_open(path)
  local ok, loaded = pcall(ffi.load, path)
  if not ok then
    return nil, path ~= SYSTEM_LIBRARY and (path .. " does not load: " .. tostring(loaded)) or nil
  end
  local has_version, version = pcall(function()
    return loaded.bsm_version()
  end)
  if not has_version then
    return nil, path .. " is not a bisemutium library"
  elseif version ~= ABI then
    return nil, path .. " has ABI " .. version .. ", this bisemutium.lua needs " .. ABI .. ", rebuild it"
  end
  local header = ("\n" .. ffi.string(loaded.bsm_header())):gsub("#ifdef __cplusplus.-#endif", "")
  header = header:gsub("\n#[^\n]*", "\n"):gsub("\n[^\n]*bsm_version%(void%);", "\n"):gsub("\n[^\n]*bsm_header%(void%);", "\n")
  local declared, why = pcall(ffi.cdef, header)
  if not declared then
    return nil, path .. " has a header ffi cannot read: " .. tostring(why)
  end
  return loaded
end

local function library_load()
  local ok, loaded = pcall(require, "ffi")
  if not ok or not loaded then
    return warn("LuaTeX offers ffi only with --shell-escape, so nothing is drawn")
  end
  ffi = loaded
  ffi.cdef("uint32_t bsm_version(void); const char *bsm_header(void);")
  local problem
  for _, path in ipairs(library_candidates()) do
    local opened, why = library_open(path)
    if opened then
      return opened
    end
    problem = problem or why
  end
  warn(problem or (library_file() .. " not found: install bisemutium, set BISEMUTIUM_LIB or put it beside bisemutium.lua"))
end

local function library_ready()
  if lib == nil then
    lib = library_load() or false
  end
  return lib
end

-- the canonical form of recipe, or nil and why it is invalid
local function recipe_normalize(recipe)
  if not library_ready() then
    return recipe
  end
  local text = ffi.new("char[?]", MESSAGE_BYTES)
  local status = lib.bsm_recipe_normalize(recipe, text, MESSAGE_BYTES)
  if status ~= 0 then
    return nil, ffi.string(text)
  end
  return ffi.string(text)
end

-- keys -------------------------------------------------------------------------------------------------------------

local function name_set(value)
  local set = {}
  if value ~= "none" then
    for name in value:gmatch("[^+%s]+") do
      set[name] = true
    end
  end
  return set
end

local function levels_parse(key, value)
  local set, known = name_set(value), name_set(HEADING_LEVELS)
  for level in pairs(set) do
    if not known[level] then
      warn(key .. " level " .. level .. " is not a heading, know " .. HEADING_LEVELS)
    end
  end
  return set
end

-- a dimension with any TeX unit, pt when it has none
local function dimension_pt(key, value)
  local ok, sp = pcall(tex.sp, tonumber(value) and value .. "pt" or value)
  if ok and sp > 0 then
    return sp / SP
  end
  warn(key .. " needs a positive dimension, got " .. value)
end

local SETTERS = {
  seed = function(value)
    local seed = math.tointeger(tonumber(value))
    if value == "random" or (seed and seed >= 0) then
      settings.seed = seed or value
    else
      warn("seed is a whole number from 0 or random, got " .. value)
    end
  end,
  density = function(value)
    local density = tonumber(value)
    if density and density >= 0 and density <= 1 then
      settings.density = density
    else
      warn("density is a number from 0 to 1, got " .. value)
    end
  end,
  banner = function(value)
    settings.banner = levels_parse("banner", value)
  end,
  sprig = function(value)
    settings.sprig = levels_parse("sprig", value)
  end,
  sprigsize = function(value)
    local size_pt = dimension_pt("sprigsize", value)
    settings.sprig_radius_pt = size_pt and size_pt / 2 or settings.sprig_radius_pt
  end,
  meadow = function(value)
    if value == "on" or value == "none" then
      settings.meadow = value == "on"
    else
      warn("meadow is on or none, got " .. value)
    end
  end,
  meadowmin = function(value)
    settings.meadow_min_pt = dimension_pt("meadowmin", value) or settings.meadow_min_pt
  end,
}

local function keys_known()
  local names = {}
  for name in pairs(RECIPE_KEYS) do
    names[#names + 1] = name
  end
  for name in pairs(SETTERS) do
    names[#names + 1] = name
  end
  table.sort(names)
  return table.concat(names, " ")
end

local snapshot_current

-- key=value pairs joined with commas; a bare word is a preset
function M.setup(text)
  local recipe = {}
  for item in text:gmatch("[^,]+") do
    local key, value = item:match("^%s*([%w_]+)%s*=%s*(.-)%s*$")
    if not key then
      key, value = "preset", item:match("^%s*(.-)%s*$")
    end
    value = value:match("^{(.*)}$") or value
    if value == "" then
      -- an empty item, as after a trailing comma
    elseif RECIPE_KEYS[key] then
      recipe[#recipe + 1] = key .. "=" .. value
    elseif SETTERS[key] then
      SETTERS[key](value)
    else
      warn("unknown key " .. key .. ", know " .. keys_known())
    end
  end
  -- one at a time, so an invalid value costs only its own key
  for _, item in ipairs(recipe) do
    local normalized, why = recipe_normalize(settings.recipe .. ";" .. item)
    if normalized then
      settings.recipe = normalized
    else
      warn(why)
    end
  end
  snapshot_current = nil
end

-- marks ------------------------------------------------------------------------------------------------------------

-- the settings in force where a mark is written, so a page draws with the keys of its place in the source and not of
-- the moment it ships out
local snapshots = {}
local snapshot_shipped
-- every mark's record: its snapshot, its kind and, for a box, its size; a heading's marks share one record
local records = {}

local function snapshot_take()
  if not snapshot_current then
    local copy = {}
    for key, value in pairs(settings) do
      copy[key] = value
    end
    snapshots[#snapshots + 1] = copy
    snapshot_current = #snapshots
  end
  return snapshot_current
end

local function record_add(kind_name, width_sp, height_sp)
  records[#records + 1] = { snapshot = snapshot_take(), kind = MARKS[kind_name], width = width_sp, height = height_sp }
  return #records
end

local function mark_node(record)
  local n = node.new("whatsit", "user_defined")
  n.user_id, n.type, n.value = MARK_ID, string.byte("d"), records[record].kind + 16 * record
  return n
end

local function node_is_mark(n)
  return n.id == WHATSIT and n.subtype == USER_DEFINED and n.user_id == MARK_ID
end

-- headings: a sectioning command sets this attribute to its record, \@afterheading unsets it, so every node of the
-- heading carries it whichever class or package builds it; the last line of its paragraphs then gets the mark
local heading_attribute = luatexbase.new_attribute("bisemutium@heading")
-- paragraphs are scanned only from a decorated heading's start to the first one broken after its end, which holds a
-- run-in heading's text
local heading_scan, heading_ended = false, false

local function heading_active()
  local record = tex.getattribute(heading_attribute)
  return record and record > 0 and record or nil
end

-- by hand: a banner or sprig written inside a heading takes over its record, so it replaces the heading's own mark
function M.mark(kind_name, width_sp, height_sp)
  local record = (kind_name == "banner" or kind_name == "sprig") and heading_active()
  if record then
    records[record].kind = MARKS[kind_name]
  else
    record = record_add(kind_name, width_sp, height_sp)
  end
  node.write(mark_node(record))
end

-- \bisemutiumoff and \bisemutiumon leave a mark too, so a page knows the switch at its first mark like any other key
function M.switch(on)
  settings.on = on
  snapshot_current = nil
  node.write(mark_node(record_add("switch")))
end

function M.heading(level)
  local kind = settings.banner[level] and "banner" or settings.sprig[level] and "sprig" or nil
  tex.setattribute("global", heading_attribute, kind and record_add(kind) or UNSET)
  heading_scan = heading_scan or kind ~= nil
  heading_ended = false
end

function M.heading_end()
  tex.setattribute("global", heading_attribute, UNSET)
  heading_ended = true
end

-- only ink counts: the paragraph a heading closes gets its \parfillskip and final penalty while the heading is open
local function list_heading(head)
  for n in node.traverse(head) do
    local record
    if n.id == GLYPH or n.id == RULE then
      record = node.has_attribute(n, heading_attribute)
    elseif (n.id == HLIST or n.id == VLIST) and n.head then
      record = list_heading(n.head)
    end
    if record and record > 0 then
      return record
    end
  end
end

luatexbase.add_to_callback("post_linebreak_filter", function(head)
  if status.output_active or not heading_scan then
    return true
  end
  heading_scan = not heading_ended
  local last_line, record
  for line in node.traverse_id(HLIST, head) do
    local found = line.head and list_heading(line.head)
    if found then
      last_line, record = line, found
    end
  end
  if record then
    last_line.head = node.insert_after(last_line.head, node.tail(last_line.head), mark_node(record))
  end
  return true
end, "bisemutium.heading")

-- measuring a shipped page -----------------------------------------------------------------------------------------

local function ink_extent(ink, from)
  local extent
  for i = from, #ink do
    local r = ink[i]
    extent = extent and { math.min(extent[1], r[1]), math.min(extent[2], r[2]), math.max(extent[3], r[3]), math.max(extent[4], r[4]) }
      or { r[1], r[2], r[3], r[4] }
  end
  return extent
end

-- graphicx scales and rotates with pdf_save, pdf_setmatrix and pdf_restore around the current point: page.matrix maps
-- what is drawn inside onto the page, { a, b, c, d, e, f } for x' = a x + c y + e and y' = b x + d y + f, nil for none
local function point_transform(matrix, x, y)
  if not matrix then
    return x, y
  end
  return matrix[1] * x + matrix[3] * y + matrix[5], matrix[2] * x + matrix[4] * y + matrix[6]
end

local function matrix_compose(outer, inner)
  if not outer then
    return inner
  end
  return {
    outer[1] * inner[1] + outer[3] * inner[2],
    outer[2] * inner[1] + outer[4] * inner[2],
    outer[1] * inner[3] + outer[3] * inner[4],
    outer[2] * inner[3] + outer[4] * inner[4],
    outer[1] * inner[5] + outer[3] * inner[6] + outer[5],
    outer[2] * inner[5] + outer[4] * inner[6] + outer[6],
  }
end

local function matrix_apply(n, x, y, page)
  if n.subtype == PDF_SAVE then
    page.matrices[#page.matrices + 1] = page.matrix or false
  elseif n.subtype == PDF_RESTORE then
    page.matrix = table.remove(page.matrices) or nil
  elseif n.subtype == PDF_SETMATRIX then
    local a, b, c, d = n.data:match("^%s*(%S+)%s+(%S+)%s+(%S+)%s+(%S+)%s*$")
    a, b, c, d = tonumber(a), tonumber(b), tonumber(c), tonumber(d)
    if a and b and c and d then
      -- pdf's y points up and the walk's down, so around (x, y) the matrix maps (u, v) to (a u - c v, d v - b u)
      page.matrix = matrix_compose(page.matrix, { a, -b, -c, d, x - a * x + c * y, y + b * x - d * y })
    end
  end
end

-- extent grown by the rectangle x0 y0 x1 y1 as matrix draws it
local function extent_add(extent, matrix, x0, y0, x1, y1)
  if matrix then
    local ax, ay = point_transform(matrix, x0, y0)
    local bx, by = point_transform(matrix, x1, y0)
    local cx, cy = point_transform(matrix, x0, y1)
    local dx, dy = point_transform(matrix, x1, y1)
    x0, y0, x1, y1 = math.min(ax, bx, cx, dx), math.min(ay, by, cy, dy), math.max(ax, bx, cx, dx), math.max(ay, by, cy, dy)
  end
  if not extent then
    return { x0, y0, x1, y1 }
  end
  extent[1], extent[2] = math.min(extent[1], x0), math.min(extent[2], y0)
  extent[3], extent[4] = math.max(extent[3], x1), math.max(extent[4], y1)
  return extent
end

local function mark_add(page, n, x, y)
  x, y = point_transform(page.matrix, x, y)
  page.marks[#page.marks + 1] = { value = n.value, x = x, y = y, ink_before = #page.ink }
end

local vlist_walk

local function hlist_walk(box, cursor_x, baseline, page)
  local extent
  for n in node.traverse(box.head) do
    local id = n.id
    if id == GLYPH or (id == RULE and n.width ~= RUNNING) then
      local height = (id == RULE and n.height == RUNNING) and box.height or n.height
      local depth = (id == RULE and n.depth == RUNNING) and box.depth or n.depth
      extent = extent_add(extent, page.matrix, cursor_x, baseline - height, cursor_x + n.width, baseline + depth)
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
      mark_add(page, n, cursor_x, baseline)
    elseif id == WHATSIT then
      matrix_apply(n, cursor_x, baseline, page)
    end
  end
  if extent then
    page.ink[#page.ink + 1] = extent
  end
end

-- a mark in a line learns the line's ink and the right end of its box, the column a sprig sits in
vlist_walk = function(box, x, cursor_y, page)
  for n in node.traverse(box.head) do
    local id = n.id
    if id == HLIST then
      cursor_y = cursor_y + n.height
      if n.head then
        local ink_from, marks_from = #page.ink + 1, #page.marks + 1
        hlist_walk(n, x + n.shift, cursor_y, page)
        local line = ink_extent(page.ink, ink_from)
        local line_x1 = point_transform(page.matrix, x + n.shift + n.width, cursor_y)
        for i = marks_from, #page.marks do
          local mark = page.marks[i]
          mark.line, mark.line_x1 = mark.line or line, mark.line_x1 or line_x1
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
        page.ink[#page.ink + 1] = extent_add(nil, page.matrix, x, cursor_y, x + n.width, cursor_y + height + depth)
      end
      cursor_y = cursor_y + height + depth
    elseif id == GLUE then
      cursor_y = cursor_y + node.effective_glue(n, box)
    elseif id == KERN then
      cursor_y = cursor_y + n.kern
    elseif node_is_mark(n) then
      mark_add(page, n, x, cursor_y)
    elseif id == WHATSIT then
      matrix_apply(n, x, cursor_y, page)
    end
  end
end

-- the ink and marks of the shipped box, in sp from the paper's top left corner
local function page_measure(box_register)
  local box = tex.box[box_register]
  local page = { ink = {}, marks = {}, matrices = {} }
  if not box then
    return page
  end
  local x, y = tex.sp("1in") + tex.hoffset, tex.sp("1in") + tex.voffset
  if box.id == VLIST then
    vlist_walk(box, x, y, page)
  else
    hlist_walk(box, x, y + box.height, page)
  end
  return page
end

-- placing ----------------------------------------------------------------------------------------------------------

local function mark_record(mark)
  return mark.value // 16
end

local function page_seed(seed, page_number)
  local base = seed == "random" and os.time() or seed
  return base * 7919 + page_number * 104729
end

-- whether r reaches into the text block's height, unlike a running head or foot
local function text_contains(shipout, r)
  return r[2] < shipout.height - shipout.text_y0 and r[4] > shipout.height - shipout.text_y1
end

-- the switch where the page's text starts: a mark before its first ink sets it, a later one is for the pages after
local function page_on(page, shipout)
  local text_ink_index = #page.ink + 1
  for i, r in ipairs(page.ink) do
    if text_contains(shipout, r) then
      text_ink_index = i
      break
    end
  end
  local on = not snapshot_shipped or snapshots[snapshot_shipped].on
  for _, mark in ipairs(page.marks) do
    local record = records[mark_record(mark)]
    if mark.ink_before >= text_ink_index then
      break
    elseif record then
      on = snapshots[record.snapshot].on
    end
  end
  return on
end

-- whether any ink reaches into x0 y0 x1 y1, in pt from the paper's bottom left corner
local function ink_meets(page, x0, y0, x1, y1, height_pt)
  for _, r in ipairs(page.ink) do
    if r[1] / SP < x1 and r[3] / SP > x0 and height_pt - r[4] / SP < y1 and height_pt - r[2] / SP > y0 then
      return true
    end
  end
  return false
end

-- the areas to decorate, in pt from the paper's bottom left corner
local function page_placements(page, shipout, page_settings)
  local placements = {}
  local function add(kind, x0, y0, x1, y1)
    placements[#placements + 1] = { kind, x0, y0, x1, y1 }
  end
  local last_of_record = {}
  for i, mark in ipairs(page.marks) do
    last_of_record[mark_record(mark)] = i
  end
  local meadow_placed = false
  local width_pt, height_pt, text_x1_pt = shipout.width / SP, shipout.height / SP, shipout.text_x1 / SP
  for i, mark in ipairs(page.marks) do
    local kind = mark.value % 16
    local record = records[mark_record(mark)]
    if not record or last_of_record[mark_record(mark)] ~= i then
      -- an earlier line of a heading that has more
    elseif BOXES[kind] then
      local side_pt = kind == MARKS.meadow and LAYOUT.meadow_side or 0
      local x0, y1 = mark.x / SP, height_pt - mark.y / SP
      local x1, y0 = x0 + record.width / SP, y1 - record.height / SP
      add(BOXES[kind], x0 - side_pt, y0, x1 + side_pt, y1)
      meadow_placed = meadow_placed or kind == MARKS.meadow
    elseif kind == MARKS.banner then
      local title_bottom_sp = mark.line and mark.line[4]
      if not title_bottom_sp then
        for _, r in ipairs(page.ink) do
          if r[4] <= mark.y and (not title_bottom_sp or r[4] > title_bottom_sp) then
            title_bottom_sp = r[4]
          end
        end
      end
      if title_bottom_sp then
        add(
          PLACEMENT.banner,
          LAYOUT.banner_side,
          height_pt - title_bottom_sp / SP - LAYOUT.banner_below,
          width_pt - LAYOUT.banner_side,
          height_pt - LAYOUT.banner_top
        )
      end
    elseif kind == MARKS.sprig and mark.line then
      local radius_pt = snapshots[record.snapshot].sprig_radius_pt
      local center_x_pt = mark.line_x1 / SP - radius_pt
      local center_y_pt = height_pt - (mark.line[2] + mark.line[4]) / 2 / SP
      local x0, y0, x1, y1 = center_x_pt - radius_pt, center_y_pt - radius_pt, center_x_pt + radius_pt, center_y_pt + radius_pt
      if not ink_meets(page, x0 - LAYOUT.sprig_room, y0, x1, y1, height_pt) then
        add(PLACEMENT.sprig, x0, y0, x1, y1)
      end
    end
  end
  -- a meadow grows under the text block's last ink, so a page with nothing in it, like a blank page whose running
  -- head is its only ink, gets none
  if page_settings.meadow and not meadow_placed then
    local foot_sp = shipout.height - shipout.text_y0
    local last_sp
    for _, r in ipairs(page.ink) do
      if text_contains(shipout, r) and (not last_sp or r[4] > last_sp) then
        last_sp = r[4]
      end
    end
    if last_sp and (foot_sp - last_sp) / SP >= page_settings.meadow_min_pt then
      local y0 = shipout.text_y0 / SP - LAYOUT.meadow_foot
      local y1 = math.min((shipout.height - last_sp) / SP - LAYOUT.meadow_gap, y0 + LAYOUT.meadow_max)
      add(PLACEMENT.meadow, shipout.text_x0 / SP - LAYOUT.meadow_side, y0, text_x1_pt + LAYOUT.meadow_side, y1)
    end
  end
  return placements
end

-- called from shipout/background with the page's geometry in sp; writes the ornaments as one pdf literal
function M.page(shipout)
  if not library_ready() then
    return
  end
  local page = page_measure(shipout.box)
  local height = shipout.height
  local first = page.marks[1] and records[mark_record(page.marks[1])]
  local snapshot = first and first.snapshot or snapshot_shipped
  local page_settings = snapshot and snapshots[snapshot] or settings
  local on = page_on(page, shipout)
  local last = page.marks[#page.marks] and records[mark_record(page.marks[#page.marks])]
  snapshot_shipped = last and last.snapshot or snapshot_shipped
  if not on then
    return
  end
  local placements = page_placements(page, shipout, page_settings)
  if TRACE then
    for _, p in ipairs(placements) do
      texio.write_nl(
        "log",
        string.format("bisemutium trace: page %d %s %.1f %.1f %.1f %.1f", shipout.page, PLACEMENT_NAMES[p[1]], p[2], p[3], p[4], p[5])
      )
    end
  end
  if #placements == 0 and page_settings.density <= 0 then
    return
  end
  local rects = ffi.new("BSM_Rect[?]", math.max(#page.ink, 1))
  for i, r in ipairs(page.ink) do
    local rect = rects[i - 1]
    rect.x0_pt, rect.x1_pt = r[1] / SP, r[3] / SP
    rect.y0_pt, rect.y1_pt = (height - r[4]) / SP, (height - r[2]) / SP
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
  local recipe = page_settings.recipe
  spec.seed, spec.density, spec.recipe = page_seed(page_settings.seed, shipout.page), page_settings.density, recipe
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
