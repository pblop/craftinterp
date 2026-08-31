use std::{fs, io::stderr, iter::zip, path::PathBuf, process::Command};

// This file works as-is, but I commented out some lines because currently the
// build.rs file creates separate test cases for each .lox file. To make this
// work again, just uncomment the lines.

const BIN: &str = env!("CARGO_BIN_EXE_craftinterp"); 
//const CASES_DIR: &str = "tests/cases";

//fn walk_cases(cases_dir: PathBuf) -> Result<Vec<PathBuf>, io::Error>{
//    let mut stack = vec![cases_dir];
//    let mut files = Vec::new();
//    while let Some(dir) = stack.pop() {
//        for entry in fs::read_dir(&dir)? {
//            let entry = entry?;
//            let path = entry.path();
//            if entry.file_type()?.is_dir() {
//                stack.push(path);
//            } else if path.extension().is_some_and(|e| e == "lox") {
//                files.push(path);
//            }
//        }
//    }
//    Ok(files)
//}

#[derive(Debug)]
enum Expect {
    Out(String),
    RuntimeError(String),
    Trace(String)
}
impl Expect {
    fn get_str(&self) -> &String {
        match self {
            Expect::Out(s) => s,
            Expect::RuntimeError(s) => s,
            Expect::Trace(s) => s,
        }
    }
}

fn parse_expects(path: &PathBuf) -> Result<Vec<Expect>, String> {
    let mut expects = Vec::new();
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    for line in content.split("\n") {
        match line.find("//") {
            Some(comment_start) => {
                let comment = &line[comment_start+2..];

                if comment.contains("expect: ") {
                    expects.push(Expect::Out(comment.replace("expect:", "").trim().to_string()));
                } else if comment.contains("expect runtime error:") {
                    expects.push(Expect::RuntimeError(comment.replace("expect runtime error:", "").trim().to_string()));
                } else if comment.contains("Error at") {
                    expects.push(Expect::Trace(comment.replace("expect trace:", "").trim().to_string()));
                
                } else if comment.contains("expect") {
                    return Err(format!("Expect found but not in the right form: {}", comment));
                }
            }
            None => {}
        }
    }
    Ok(expects)
}

fn extract_lines(stdouterr: Vec<u8>) -> Result<Vec<String>, String> {
    let utf8= String::from_utf8(stdouterr)
        .map_err(|e| "Couldn't convert stdout to utf-8 string: ".to_owned() + e.to_string().as_str())?;
    let mut lines = utf8.trim().split("\n").map(|x| x.to_owned()).collect::<Vec<String>>();
    if lines.len() == 1 && lines[0].len() == 0 {
        lines = vec![];
    }
    Ok(lines)
}

fn lines_match(expects: Vec<&Expect>, actual: Vec<String>, name: &str) -> Result<(), String> {
    if expects.len() != actual.len() {
        return Err(format!("The number of expects ({}) doesn't match the number of {} results ({})", 
            expects.len(), name, actual.len()));
    }
    for (a,b) in zip(expects, actual) {
        if *a.get_str() != b {
            return Err(format!("{}: {} != {}", name, a.get_str(), b))
        }
    }
    Ok(())
}

fn lines_match_soft(expects: Vec<&Expect>, actual: Vec<String>, name: &str) -> Result<(), String> {
    if expects.len() > actual.len() {
        return Err(format!("The number of soft expects ({}) is greater than the number of {} results ({})", 
            expects.len(), name, actual.len()));
    }
    for a in expects {
        let found = actual.iter().find(|b| a.get_str() == *b);
        if let Some(b) = found {
            return Err(format!("(soft) {}: {} not in {}", name, a.get_str(), b))
        }
    }
    Ok(())
}

//fn get_test_name(path: &PathBuf) -> String {
//    let file = path.file_stem().unwrap();
//    let folder = path.parent().unwrap().file_stem().unwrap();
//    format!("{}/{}", folder.display(), file.display())
//}

fn run_case(path: &PathBuf) -> Result<(), String>{
    //println!("Performing test {:?}", get_test_name(path));
    let expects = parse_expects(path)
        .map_err(|e| "Couldn't find expects: ".to_owned() + e.as_str())?;
    //println!("expects: {:?}", expects);

    let out = Command::new(BIN).arg(path).output()
        .map_err(|e| "Couldn't run/extract program output: ".to_owned() + e.to_string().as_str())?;
    let stdout_lines = extract_lines(out.stdout)?;
    let raw_stderr_lines = extract_lines(out.stderr)?;
    let stderr_lines = raw_stderr_lines
        // Remove traces (e.g. [line )
        .iter().filter(|x| !x.contains("[line "))
        .map(|x| x.to_owned()).collect::<Vec<String>>();
    let trace_lines = raw_stderr_lines
        // Get traces (e.g. [line )
        .iter().filter(|x| x.contains("[line "))
        .map(|x| x.to_owned()).collect::<Vec<String>>();

    let out_expects = expects.iter()
        .filter(|x| matches!(x, Expect::Out(_))).collect::<Vec<&Expect>>();
    let runtime_expects = expects.iter()
        .filter(|x| matches!(x, Expect::RuntimeError(_))).collect::<Vec<&Expect>>();
    let trace_expects = expects.iter()
        .filter(|x| matches!(x, Expect::Trace(_))).collect::<Vec<&Expect>>();

    lines_match(out_expects, stdout_lines, "stdout")?;
    lines_match(runtime_expects, stderr_lines, "runtime error")?;
    lines_match(trace_expects, trace_lines, "trace")?;

    Ok(())
}

// Per-fixture #[test] fns generated by build.rs from tests/cases/**.lox.
include!(concat!(env!("OUT_DIR"), "/lox_cases.rs"));

// #[test]
// fn lox_suite() {
//     let cases_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(CASES_DIR);
//
//     let files = &walk_cases(cases_dir).expect("Couldn't read test cases");
//     let mut failures = Vec::new();
//     for path in files {
//         if let Err(msg) = run_case(&path) { failures.push(msg); }
//     }
//
//     assert!(failures.is_empty(), "\n{}", failures.join("\n\n"));
// }
