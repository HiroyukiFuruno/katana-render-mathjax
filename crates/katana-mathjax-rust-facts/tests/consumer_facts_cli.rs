use std::process::Command;

#[test]
fn consumer_facts_requires_a_source_path() {
    let result = Command::new(env!("CARGO_BIN_EXE_mathjax_consumer_facts"))
        .output()
        .expect("launch the packaged Rust facts CLI");

    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let stderr = std::str::from_utf8(&result.stderr).expect("Rust facts diagnostic");
    assert!(stderr.contains("usage: mathjax_consumer_facts [mode] <source> <owner-profile.json>"));
}
