use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

const ALLOWED: [(&str, &[&str]); 2] = [("ariane-core", &["ariane-model"]), ("ariane-model", &[])];

fn dependencies(workspace: &Path, name: &str) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let output = Command::new(env!("CARGO"))
        .current_dir(workspace)
        .args([
            "tree",
            "--locked",
            "--offline",
            "--package",
            name,
            "--depth",
            "1",
        ])
        .args(["--prefix", "none", "--format", "{p}", "--target", "all"])
        .args(["--edges", "normal,build,dev"])
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    let text = String::from_utf8(output.stdout)?;
    let mut names = text.lines().filter_map(|line| line.split(' ').next());
    if names.next() != Some(name) {
        return Err(format!("cargo does not list {name} first").into());
    }
    Ok(names.map(str::to_owned).collect())
}

#[test]
fn each_crate_depends_only_on_what_its_line_allows() -> Result<(), Box<dyn Error>> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, allowed) in ALLOWED {
        let expected = allowed.iter().map(ToString::to_string).collect();
        assert_eq!(dependencies(&workspace, name)?, expected, "{name}");
    }
    Ok(())
}

#[test]
fn every_crate_has_its_line() -> Result<(), Box<dyn Error>> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(crates)? {
        found.insert(format!("ariane-{}", entry?.file_name().to_string_lossy()));
    }
    assert_eq!(found, ALLOWED.map(|(name, _)| name.to_owned()).into());
    Ok(())
}
