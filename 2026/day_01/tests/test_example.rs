use assert_cmd::cargo::cargo_bin_cmd;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

#[test]
fn test_example() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo_bin_cmd!("day_01");

    let mut file_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    file_path.push("example.txt");
    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let assert = cmd.write_stdin(contents).assert();
    assert.stdout("Multiplying the three IDs that appear most often gives 186276.\nMultiplying the three IDs that appear least often gives 193050.\n");

    Ok(())
}
