use std::{fs, io, iter::zip, path::{Path, PathBuf}, process::Command};

const BIN: &str = env!("CARGO_BIN_EXE_craftinterp"); 

fn walk_cases(cases_dir: PathBuf) -> Result<Vec<PathBuf>, io::Error>{
    let mut stack = vec![cases_dir];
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

fn parse_expects(path: &PathBuf) -> Result<Vec<String>, String> {
    let mut expects = Vec::new();
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    for line in content.split("\n") {
        match line.find("//") {
            Some(comment_start) => {
                let comment = &line[comment_start+2..];

                if comment.contains("expect: ") {
                    expects.push(comment.replace("expect:", "").trim().to_string());
                } else if comment.contains("expect") {
                    return Err(format!("Expect found but not in the right form: {}", comment));
                }
            }
            None => {}
        }
    }
    Ok(expects)
}

fn run_case(path: &PathBuf) -> Result<(), String>{
    println!("Performing test {:?}", path.file_prefix().unwrap());
    let expects = parse_expects(path)
        .map_err(|e| "Couldn't find expects: ".to_owned() + e.as_str())?;
    println!("expects: {:?}", expects);

    let out = Command::new(BIN).arg(path).output()
        .map_err(|e| "Couldn't run/extract program output: ".to_owned() + e.to_string().as_str())?;
    let stdout = String::from_utf8(out.stdout)
        .map_err(|e| "Couldn't convert stdout to utf-8 string: ".to_owned() + e.to_string().as_str())?;
    let mut out_lines = stdout.trim().split("\n").collect::<Vec<&str>>();
    if out_lines.len() == 1 && out_lines[0].len() == 0 {
        out_lines = vec![];
    }

    println!("out: {:?}", out_lines);

    let equal = expects.len() == out_lines.len() && zip(expects, out_lines)
        .map(|(a, b) | a == b.to_owned())
        .all(|x| x);

    println!("{:?}", equal);
    Ok(())
}

#[test]
fn lox_suite() {
    let cases_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");

    let files = &walk_cases(cases_dir).expect("Couldn't read test cases");
    let mut failures = Vec::new();
    for path in files {
        if let Err(msg) = run_case(&path) { failures.push(msg); }
    }

    assert!(failures.is_empty(), "\n{}", failures.join("\n\n"));

}
