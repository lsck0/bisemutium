//! Typesets every document in `tests/latex` with lualatex and checks what bisemutium placed against the document's own
//! comments: `% page N: kinds` lists a page's placements in order, a page not listed gets none, `% inside kind x0 y0 x1
//! y1` bounds every placement of a kind in pt, and `% warning text` is a warning the log must have, which also allows it.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

const TRACE_PREFIX: &str = "bisemutium trace: page ";
const WARNING_PREFIX: &str = "Package bisemutium Warning: ";
const PAGE_PREFIX: &str = "% page ";
const INSIDE_PREFIX: &str = "% inside ";
const WARNING_EXPECTED_PREFIX: &str = "% warning ";
/// keeps lualatex from wrapping log lines, so a trace or warning stays on one line
const LOG_LINE_LENGTH_MAX: &str = "100000";

struct Placement {
    page: u32,
    kind: String,
    area_pt: [f64; 4],
}

#[derive(Default)]
struct Expectation {
    pages: BTreeMap<u32, Vec<String>>,
    insides: Vec<(String, [f64; 4])>,
    warnings: Vec<String>,
}

fn area_parse(words: &[&str]) -> Result<[f64; 4], String> {
    let numbers: Vec<f64> = words.iter().map(|word| word.parse::<f64>().map_err(|e| format!("`{word}`: {e}"))).collect::<Result<_, _>>()?;
    numbers.try_into().map_err(|numbers: Vec<f64>| format!("an area needs 4 numbers, got {}", numbers.len()))
}

fn expectation_parse(source: &str) -> Result<Expectation, String> {
    let mut expectation = Expectation::default();
    for line in source.lines() {
        if let Some(rest) = line.strip_prefix(PAGE_PREFIX) {
            let (page, kinds) = rest.split_once(':').ok_or_else(|| format!("`{line}` has no colon"))?;
            let page = page.trim().parse().map_err(|e| format!("`{line}`: {e}"))?;
            expectation.pages.insert(page, kinds.split_whitespace().map(str::to_owned).collect());
        } else if let Some(rest) = line.strip_prefix(INSIDE_PREFIX) {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let (kind, area) = words.split_first().ok_or_else(|| format!("`{line}` names no kind"))?;
            expectation.insides.push(((*kind).to_owned(), area_parse(area)?));
        } else if let Some(rest) = line.strip_prefix(WARNING_EXPECTED_PREFIX) {
            expectation.warnings.push(rest.to_owned());
        }
    }
    Ok(expectation)
}

fn placement_parse(line: &str) -> Result<Placement, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [page, kind, area @ ..] = words.as_slice() else { return Err(format!("trace `{line}` is too short")) };
    Ok(Placement {
        page: page.parse().map_err(|e| format!("trace `{line}`: {e}"))?,
        kind: (*kind).to_owned(),
        // lualatex may append its own page counter, like `[3]`, to the line
        area_pt: area_parse(area.get(..4).ok_or_else(|| format!("trace `{line}` has no area"))?)?,
    })
}

fn area_contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    outer[0] <= inner[0] && outer[1] <= inner[1] && inner[2] <= outer[2] && inner[3] <= outer[3]
}

/// `cargo test` builds only the rlib, so the library lualatex loads is built here, in the profile of this test
fn library_build() -> PathBuf {
    let profile = if cfg!(debug_assertions) { "dev" } else { "release" };
    let output = Command::new(env!("CARGO"))
        .args(["build", "--lib", "--message-format=json", "--profile", profile])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "cargo build failed:\n{}", String::from_utf8_lossy(&output.stderr));
    let file = format!("{}bisemutium{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    String::from_utf8_lossy(&output.stdout)
        .split('"')
        .find(|word| word.ends_with(&format!("/{file}")))
        .map_or_else(|| panic!("cargo build reported no {file}"), PathBuf::from)
}

fn document_typeset(document: &Path, library: &Path, output: &Path) -> Result<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(output).map_err(|e| format!("{}: {e}", output.display()))?;
    let status = Command::new("lualatex")
        .args(["--shell-escape", "-interaction=nonstopmode", "-halt-on-error"])
        .arg(format!("-output-directory={}", output.display()))
        .arg(document)
        .env("TEXINPUTS", format!("{}//:", root.join("tex").display()))
        .env("BISEMUTIUM_LIB", library)
        .env("BISEMUTIUM_TRACE", "1")
        .env("max_print_line", LOG_LINE_LENGTH_MAX)
        .output()
        .map_err(|e| format!("cannot run lualatex, which these tests need: {e}"))?
        .status;
    let stem = document.file_stem().and_then(|stem| stem.to_str()).ok_or("document names are UTF-8")?;
    let log_path = output.join(format!("{stem}.log"));
    let log = std::fs::read_to_string(&log_path).map_err(|e| format!("{}: {e}", log_path.display()))?;
    if !status.success() {
        return Err(format!("lualatex failed, see {}", log_path.display()));
    }
    Ok(log)
}

fn document_check(document: &Path, library: &Path) -> Result<(), String> {
    let expectation = expectation_parse(&std::fs::read_to_string(document).map_err(|e| e.to_string())?)?;
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join("latex").join(document.file_stem().ok_or("document has a name")?);
    let log = document_typeset(document, library, &output)?;
    let placements: Vec<Placement> = log.lines().filter_map(|line| line.strip_prefix(TRACE_PREFIX)).map(placement_parse).collect::<Result<_, _>>()?;
    let mut problems = Vec::new();

    let mut pages: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for placement in &placements {
        pages.entry(placement.page).or_default().push(placement.kind.clone());
    }
    for page in expectation.pages.keys() {
        pages.entry(*page).or_default();
    }
    for (page, placed) in &pages {
        let expected = expectation.pages.get(page).cloned().unwrap_or_default();
        if *placed != expected {
            problems.push(format!("page {page} placed [{}], expected [{}]", placed.join(" "), expected.join(" ")));
        }
    }
    for (kind, area) in &expectation.insides {
        for placement in placements.iter().filter(|placement| &placement.kind == kind && !area_contains(*area, placement.area_pt)) {
            problems.push(format!("page {} {kind} {:?} is outside {area:?}", placement.page, placement.area_pt));
        }
    }
    let warnings: Vec<&str> = log.lines().filter_map(|line| line.strip_prefix(WARNING_PREFIX)).collect();
    for expected in &expectation.warnings {
        if !warnings.iter().any(|warning| warning.contains(expected.as_str())) {
            problems.push(format!("no warning `{expected}`"));
        }
    }
    for warning in &warnings {
        if !expectation.warnings.iter().any(|expected| warning.contains(expected.as_str())) {
            problems.push(format!("unexpected warning `{warning}`"));
        }
    }
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\n  ")) }
}

#[test]
fn documents_place_what_they_expect() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("latex");
    let mut documents: Vec<PathBuf> = std::fs::read_dir(&directory)
        .expect("tests/latex is readable")
        .map(|entry| entry.expect("tests/latex is readable").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "tex"))
        .collect();
    documents.sort();
    assert!(!documents.is_empty(), "tests/latex has no documents");
    let library = library_build();
    let failures: Vec<String> = thread::scope(|scope| {
        // every check starts before the first is joined
        let mut checks = Vec::with_capacity(documents.len());
        for document in &documents {
            checks.push((document, scope.spawn(|| document_check(document, &library))));
        }
        checks
            .into_iter()
            .filter_map(|(document, check)| match check.join().expect("a check does not panic") {
                Ok(()) => None,
                Err(problem) => Some(format!("{}:\n  {problem}", document.display())),
            })
            .collect()
    });
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
