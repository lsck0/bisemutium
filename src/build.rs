use std::{fmt::Write, path::Path};

const KINDS: [(&str, &str); 3] = [("motif", "Motif"), ("carrier", "Carrier"), ("ornament", "Ornament")];

fn pascal_case(name: &str) -> String {
    name.split('_').map(|word| word[..1].to_ascii_uppercase() + &word[1..]).collect()
}

fn registry_write(root: &Path, out: &Path, kind: &str, trait_name: &str) {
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
        assert!(
            name.split('_').all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())),
            "{kind} file {name}.rs: names are lowercase words joined by single underscores"
        );
        let path = directory.join(format!("{name}.rs")).display().to_string();
        let type_name = pascal_case(name);
        let _ = writeln!(modules, "pub struct {type_name};\n#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(entries, "    ({name:?}, &{type_name}),");
    }
    let code = format!("{modules}pub const ALL: &[(&str, &dyn {trait_name})] = &[\n{entries}];\n");
    let target = out.join(format!("{kind}.rs"));
    std::fs::write(&target, code).unwrap_or_else(|e| panic!("cannot write {}: {e}", target.display()));
}

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    for (kind, trait_name) in KINDS {
        registry_write(Path::new(&root), Path::new(&out), kind, trait_name);
    }
}
