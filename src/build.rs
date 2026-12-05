use std::{fmt::Write, path::Path};

const KINDS: [(&str, &str, &str); 3] = [("motif", "MOTIF", "Motif"), ("carrier", "CARRIER", "Carrier"), ("ornament", "ORNAMENT", "Ornament")];

fn registry_write(root: &Path, out: &Path, kind: &str, constant: &str, trait_name: &str) {
    let directory = root.join("src").join(kind);
    println!("cargo::rerun-if-changed={}", directory.display());
    let mut names: Vec<String> = std::fs::read_dir(&directory)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", directory.display()))
        .map(|entry| entry.unwrap_or_else(|e| panic!("cannot read {}: {e}", directory.display())).path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| path.file_stem().and_then(|stem| stem.to_str()).expect("generator file names are UTF-8").to_owned())
        .collect();
    names.sort();
    let mut modules = String::new();
    let mut entries = String::new();
    for name in &names {
        assert!(name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{kind} file {name}.rs: names are lowercase identifiers");
        let path = directory.join(format!("{name}.rs")).display().to_string();
        let _ = writeln!(modules, "#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(entries, "    ({name:?}, {name}::{constant}),");
    }
    let code = format!("{modules}pub const ALL: &[(&str, &dyn {trait_name})] = &[\n{entries}];\n");
    let target = out.join(format!("{kind}.rs"));
    std::fs::write(&target, code).unwrap_or_else(|e| panic!("cannot write {}: {e}", target.display()));
}

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    for (kind, constant, trait_name) in KINDS {
        registry_write(Path::new(&root), Path::new(&out), kind, constant, trait_name);
    }
}
