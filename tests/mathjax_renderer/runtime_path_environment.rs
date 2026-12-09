use super::input;
use katana_render_mathjax::{RenderError, RenderKind, RuntimePathResolver};
use std::process::Command;

#[test]
fn runtime_path_environment_routes_are_isolated() {
    let executable = std::env::current_exe().expect("test executable path");
    let cases = [
        ("runtime_path_environment::bundled_runtime_child", None),
        ("runtime_path_environment::empty_runtime_child", Some("")),
    ];
    for (case, value) in cases {
        let mut command = Command::new(&executable);
        command.args(["--exact", case, "--ignored", "--nocapture"]);
        if let Some(value) = value {
            command.env("MATHJAX_JS", value);
        } else {
            command.env_remove("MATHJAX_JS");
        }
        let output = command.output().expect("isolated MathJax runtime test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("MathJax runtime route verified"),
            "{case} failed: {stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
#[ignore = "親テストがMATHJAX_JSを除去した隔離プロセスで実行する"]
fn bundled_runtime_child() {
    assert!(std::env::var_os("MATHJAX_JS").is_none());
    let (path, renderer) = RuntimePathResolver::resolve_renderer(RenderKind::MathJax, None, None)
        .expect("bundled MathJax renderer");
    assert!(path.ends_with("generated/mathjax-runtime.min.js"));

    let output = renderer
        .render(&input("x^2", false))
        .expect("bundled MathJax render");
    assert!(output.svg.contains("<svg"));
    assert!(output.diagnostics.errors.is_empty());

    let resolved =
        RuntimePathResolver::resolve(RenderKind::MathJax, None).expect("bundled MathJax path");
    assert!(resolved.ends_with("generated/mathjax-runtime.min.js"));
    println!("MathJax runtime route verified");
}

#[test]
#[ignore = "親テストが空のMATHJAX_JSを設定した隔離プロセスで実行する"]
fn empty_runtime_child() {
    let renderer_result = RuntimePathResolver::resolve_renderer(RenderKind::MathJax, None, None);
    assert!(matches!(
        renderer_result,
        Err(RenderError::RuntimeResolution(message))
            if message.contains("MATHJAX_JS is empty")
    ));

    let path_result = RuntimePathResolver::resolve(RenderKind::MathJax, None);
    assert!(matches!(
        path_result,
        Err(RenderError::RuntimeResolution(message))
            if message.contains("MATHJAX_JS is empty")
    ));
    println!("MathJax runtime route verified");
}
