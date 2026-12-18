# bisemutium

LuaLaTeX package that grows little mathematical gardens into the empty space of your pages. Every chapter gets a banner
over its title, every section heading gets a sprig, and pages that end early get a meadow at the bottom.

The drawing is done by a Rust library, the LaTeX side measures the page and calls it through LuaTeX's FFI.

I got the idea from flora, the ornament grower in my math notes, and wanted it as a real package.

![Chapter opener with an Apollonian gasket and knots grown on a vine](docs/images/banner.png)

## Use

```latex
\usepackage[garden, seed=3]{bisemutium}
```

That is all a document needs. Options are the keys below, a bare word is a preset, and `\bisemutiumsetup` takes the same
keys later on.

The one thing outside the document is the compiler. bisemutium draws only under LuaLaTeX with `--shell-escape`, since
LuaTeX offers its FFI only then. Anywhere else it warns once and draws nothing, so the document still builds and breaks
its pages the same way. For latexmk, this goes into `.latexmkrc`.

```perl
$pdf_mode = 4;
$lualatex = 'lualatex --shell-escape %O %S';
```

The Lua side finds the library by itself. It takes `BISEMUTIUM_LIB` when it is set, otherwise it looks beside
`bisemutium.lua`, then in a checkout's `.build/release`, then on the system's library path. The library carries its own
C header, so nothing else has to be installed next to the package. From a checkout it goes like this.

```sh
cargo build --release
TEXINPUTS=path/to/bisemutium/tex//: lualatex --shell-escape main.tex
```

## What it draws

Section headings get a sprig.

![Section heading with a sprig](docs/images/sprig.png)

Pages that end early get a meadow.

![Meadow of plants, blooms and dragonflies at a page foot](docs/images/meadow.png)

Headings are found without patching the class. Every node from a sectioning command to its `\@afterheading` is tagged,
and the heading's last line gets the banner or sprig. This works with the standard classes, memoir, titlesec and
KOMA-Script with its `\addchap`, `\addsec` and `\addpart`, starred headings included. For a heading built without a
sectioning command, put `\bisemutiumbanner` after it or `\bisemutiumsprig` into its line. Inside a real heading these
replace its own mark rather than adding a second one.

Decorations also go anywhere by hand.

```latex
\bisemutiumpreset{garden}
\bisemutiumheader[80pt]
\bisemutiumdivider[40pt]
\bisemutiummeadow[120pt]
```

![A header band and a divider between paragraphs, preset crystal](docs/images/header-divider.png)

Pages between `\bisemutiumoff` and `\bisemutiumon` stay empty. A page goes by the switch where its text starts.

Every setting can change between chapters, `examples/demo.tex` uses a different one per chapter.

![Four chapter openers with different motifs and carriers](docs/images/recipes.png)

## Keys

| key         | values                                           | default                                             |
| ----------- | ------------------------------------------------ | --------------------------------------------------- |
| `motif`     | motifs joined with `+`, the first is the big one | `hyperbolic`                                        |
| `carrier`   | `vine` `scroll` `garland` `branch`               | `vine`                                              |
| `ornament`  | ornaments joined with `+`, or `none`             | all but `hopper` `dendrite` `sierpinski` `pendants` |
| `banner`    | heading levels joined with `+`, or `none`        | `chapter`                                           |
| `focal`     | `on` or `none`, the big motif at a banner's root | `on`                                                |
| `meadow`    | `on` or `none`                                   | `on`                                                |
| `meadowmin` | empty text block a page foot needs for a meadow  | `90pt`                                              |
| `sprig`     | heading levels joined with `+`, or `none`        | `section`                                           |
| `sprigsize` | sprig size, any TeX unit, pt when bare           | `24pt`                                              |
| `density`   | how much leftover space to fill, 0 to 1          | `0`                                                 |
| `seed`      | whole number or `random`                         | `1`                                                 |
| `preset`    | sets `motif`, `carrier` and `ornament` at once   |                                                     |

The motifs are `apollonian bismuth complex curve hyperbolic knot penrose plant snowflake trochoid voronoi wallpaper`.

The ornaments are
`koch fern hopper dendrite sierpinski blooms solids pendants butterflies dragonflies snails ground tendrils stars rule`.

The heading levels are `part chapter section subsection subsubsection paragraph subparagraph`. An article gets banners
with `banner=section`.

The presets are `garden crystal geometry tiling curves`. Keys after a preset override it.

Every key takes effect where it is set, a page draws with the keys in force at its first decoration.

## Macros

| macro                              |                                                       |
| ---------------------------------- | ----------------------------------------------------- |
| `\bisemutiumsetup{key=value, ...}` | sets keys                                             |
| `\bisemutiumpreset{name}`          | same as `\bisemutiumsetup{preset=name}`               |
| `\bisemutiumheader[80pt]`          | a banner, 80pt tall                                   |
| `\bisemutiumdivider[40pt]`         | a small vine between paragraphs                       |
| `\bisemutiummeadow[120pt]`         | a meadow, 120pt tall, the page then gets no other one |
| `\bisemutiumbanner`                | a banner after a chapter head you built yourself      |
| `\bisemutiumsprig`                 | a sprig in a heading line you built yourself          |
| `\bisemutiumoff`, `\bisemutiumon`  | no decorations on the pages in between                |

## Try it

```sh
cargo build --release
cd examples && latexmk -pvc try.tex
```

Change `try.tex`, save, and latexmk rebuilds `build/try.pdf`.

## Arch

There is `bisemutium-git` in the AUR, built from `packaging/aur`. It installs into the TeX tree, so plain
`lualatex --shell-escape main.tex` finds it.

## Development

Builds go to `.build`. `cargo make` lists all tasks, `cargo make check` runs the formatters, typos, `cargo deny`,
clippy, rustdoc, the tests and the release build, and `cargo make examples` builds the examples.

The tests in `tests/latex` need lualatex. Each typesets a small document and checks what its pages got against the
document's own comments, so `% page 1: banner meadow` means page 1 gets a banner and a meadow and nothing else.

The recipe keys `motif`, `carrier`, `ornament`, `focal` and `preset` belong to the library, which validates them and
hands back the canonical recipe through `bsm_recipe_normalize`. `tex/bisemutium.lua` owns the page. It reads the other
keys, finds the headings, and measures and places. `include/bisemutium.h` is the whole ABI, embedded in the library as
`bsm_header`, and a test keeps its `BSM_VERSION` in step with `src/abi.rs`.

## Adding a generator

Every generator is one file, `src/build.rs` picks it up by its file name and declares a unit struct named after it, so
`src/motif/snowflake.rs` gets `super::Snowflake`.

- A motif lives in `src/motif/<name>.rs` and implements `Motif` for its struct with `draw`, `fill` or both. `draw` draws
  one in a disc, `fill` fills a whole page, and each defaults to the other.
- A carrier lives in `src/carrier/<name>.rs` and implements `Carrier`, its `grow` returns the strands and the spots
  where motifs can sit.
- An ornament lives in `src/ornament/<name>.rs` and implements `Ornament`, its `grow` draws along the strands and
  `places` says where it shows up, everywhere unless it overrides it.

`cargo make test` renders every generator on a sample page, so a new one is checked without a TeX run.

`cargo fmt` doesn't see these files because they are included by the registry, so use `cargo make fmt`.
