use std::fmt::Write as _; // for writeln! into a String
use std::fs;
use std::path::{Path, PathBuf};
use std::{env, io};

const CASES_DIR: &str = "tests/cases";

fn main() {
    let cases = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join(CASES_DIR);
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // --- collect fixtures ---
    let mut files = walk_cases(&cases).unwrap();
    files.sort();

    // --- emit one #[test] per fixture ---
    let mut src = String::new();
    for f in &files {
        let name = get_test_name(&cases, f);
        writeln!(
            src,
            "#[test] fn {name}() {{ run_case(&std::path::PathBuf::from(r#\"{}\"#)).unwrap(); }}",
            f.display()
        )
        .unwrap();
    }

    fs::write(out.join("lox_cases.rs"), src).unwrap();

    // --- rerun triggers (narrows Cargo's cache key to exactly these) ---
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", cases.display());
    // (optional: also emit one per file in the loop above)
}

/// Recursively collect every `*.lox` under `dir`.
fn walk_cases(cases_dir: &PathBuf) -> Result<Vec<PathBuf>, io::Error> {
    let mut stack = vec![cases_dir.to_owned()];
    let mut files = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "lox") {
                files.push(path);
            }
        }
    }
    Ok(files)
}

/// `tests/cases/assignment/global.lox`  ->  `case_assignment_global`
fn get_test_name(cases: &PathBuf, path: &PathBuf) -> String {
    let no_prefix = path.strip_prefix(cases).unwrap();
    let no_extension = no_prefix.with_extension("");
    let mapped = no_extension.as_os_str().to_owned().into_string().unwrap();
    "case_".to_owned()
        + mapped
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect::<String>()
            .as_str()
}
