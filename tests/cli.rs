use std::{
    path::Path,
    process::{Command, Output},
};

fn run(fixture: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_assignments"))
        .arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests")
                .join(fixture),
        )
        .output()
        .expect("start assignments")
}

#[test]
fn assigns_choices_to_maximize_total_satisfaction() {
    let output = run("valid.csv");
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(output.stdout, b"Alice -> 2\nBob -> 1\n");
}

#[test]
fn rejects_duplicate_choices_before_assigning_anyone() {
    let output = run("invalid.csv");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Alice has a duplicate choice: 1"));
}
