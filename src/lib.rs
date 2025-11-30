use std::fs;
use std::path::PathBuf;

pub fn read_input(day: u8) -> anyhow::Result<String> {
    let filename = format!("inputs/day{:02}.txt", day);
    let path = project_root().join(filename);
    let input = fs::read_to_string(path)?;
    Ok(input)
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// Handy split helpers
pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines()
        .map(|l| l.trim_end())
        .filter(|l| !l.is_empty())
}
