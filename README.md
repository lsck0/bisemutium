# bisemutium

LuaLaTeX package that grows little mathematical gardens into the empty space of your pages. Every chapter gets a banner
over its title, every section heading gets a sprig, and pages that end early get a meadow at the bottom.

The drawing is done by a Rust library, the LaTeX side measures the page and calls it through LuaJIT's FFI.

I got the idea from flora, the ornament grower in my math notes, and wanted it as a real package.

![Chapter opener with an Apollonian gasket and knots grown on a vine](docs/images/banner.png)

## Use

```sh
cargo build --release
TEXINPUTS=path/to/bisemutium/tex//: lualatex --shell-escape main.tex
```

```latex
\usepackage{bisemutium}
\bisemutiumsetup{motif=apollonian+knot, carrier=scroll}
```

It only works with LuaLaTeX and `--shell-escape`. Anywhere else it warns and draws nothing.

## What it draws

Section headings get a sprig.

![Section heading with a sprig](docs/images/sprig.png)

Pages that end early get a meadow.

![Meadow of plants, blooms and dragonflies at a page foot](docs/images/meadow.png)

Banners and sprigs hook into `\@makechapterhead` and `\@seccntformat`. If your class builds headings differently, put
`\bisemutiumbanner` after the chapter head and `\bisemutiumsprig` into the heading line yourself.

Decorations also go anywhere by hand.

```latex
\bisemutiumpreset{garden}
\bisemutiumheader[80pt]
\bisemutiumdivider[40pt]
\bisemutiummeadow[120pt]
```

![A header band and a divider between paragraphs, preset crystal](docs/images/header-divider.png)

Pages between `\bisemutiumoff` and `\bisemutiumon` stay empty.

Every setting can change between chapters, `examples/demo.tex` uses a different one per chapter.

![Four chapter openers with different motifs and carriers](docs/images/recipes.png)

## Keys

| key         | values                                           | default                                             |
| ----------- | ------------------------------------------------ | --------------------------------------------------- |
| `motif`     | motifs joined with `+`, the first is the big one | `hyperbolic`                                        |
| `carrier`   | `vine` `scroll` `garland` `branch`               | `vine`                                              |
| `ornament`  | ornaments joined with `+`, or `none`             | all but `hopper` `dendrite` `sierpinski` `pendants` |
| `banner`    | `chapter` or `none`                              | `chapter`                                           |
| `meadow`    | `on` or `none`                                   | `on`                                                |
| `sprig`     | heading levels joined with `+`, or `none`        | `section`                                           |
| `sprigsize` | sprig size in pt                                 | `24`                                                |
| `density`   | how much leftover space to fill, 0 to 1          | `0`                                                 |
| `seed`      | number or `random`                               | `1`                                                 |
| `preset`    | sets `motif`, `carrier` and `ornament` at once   |                                                     |

The motifs are `apollonian bismuth complex curve hyperbolic knot penrose plant snowflake trochoid voronoi wallpaper`.

The ornaments are
`koch fern hopper dendrite sierpinski blooms solids pendants butterflies dragonflies snails ground tendrils stars rule`.

The presets are `garden crystal geometry tiling curves`. Keys after a preset override it.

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

Builds go to `.build`. `cargo make` lists all tasks, `cargo make check` runs rustfmt, typos, `cargo deny`, clippy and
rustdoc, and `cargo make examples` builds the examples.

## Adding a generator

Every generator is one file, `src/build.rs` picks it up by its file name.

- A motif lives in `src/motif/<name>.rs`, exports `pub const MOTIF: &dyn Motif` and implements `draw`, `fill` or both.
  `draw` draws one in a disc, `fill` fills a whole page.
- A carrier lives in `src/carrier/<name>.rs`, exports `pub const CARRIER: &dyn Carrier` and its `grow` returns the
  strands and the spots where motifs can sit.
- An ornament lives in `src/ornament/<name>.rs`, exports `pub const ORNAMENT: &dyn Ornament`, its `grow` draws along the
  strands and `grows_in` says where it shows up.

`cargo fmt` doesn't see these files because they are included by the registry, so use `cargo make fmt`.
