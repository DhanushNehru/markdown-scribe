use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn unsupported_pdf_fails_before_writing_output() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("render-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("input.md"), "# Sample").unwrap();
    fs::write(dir.join("out.html"), "existing").unwrap();

    let render = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_markdown-scribe"));
        command
            .current_dir(&dir)
            .args(["render", "--input", "input.md", "--output", "out.html"]);
        command
    };
    let result = render().args(["--pdf", "out.pdf"]).output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("PDF export is not implemented"));
    assert!(!String::from_utf8_lossy(&result.stdout).contains("PDF rendered"));
    assert!(!dir.join("out.pdf").exists());
    assert_eq!(
        fs::read_to_string(dir.join("out.html")).unwrap(),
        "existing"
    );

    let html = render().output().unwrap();
    assert!(html.status.success());
    let output = fs::read_to_string(dir.join("out.html")).unwrap();
    assert!(output.contains("<h1>Sample</h1>"));
    fs::remove_file(dir.join("out.html")).unwrap();
    fs::remove_file(dir.join("input.md")).unwrap();
    fs::remove_dir(dir).unwrap();
}
