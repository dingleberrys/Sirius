use std::process::{Command, Output};

fn sirius(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sirius"))
        .args(args)
        .output()
        .expect("could not launch sirius")
}

#[test]
fn help_lists_usage() {
    let output = sirius(&["--help"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage: sirius"));
    assert_eq!(output.stdout, sirius(&["-h"]).stdout);
    #[cfg(not(windows))]
    assert_eq!(output.stdout, sirius(&[]).stdout);
}

#[test]
fn version_matches_the_manifest() {
    let output = sirius(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        concat!("sirius ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
}

#[test]
fn info_reports_the_platform_and_directory() {
    let output = sirius(&["info"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains(std::env::consts::OS));
    assert!(text.contains(std::env::consts::ARCH));
    assert!(text.contains(&std::env::current_dir().unwrap().display().to_string()));
}

#[test]
fn invalid_arguments_report_usage_errors() {
    for args in [&["unknown"][..], &["info", "extra"]] {
        let output = sirius(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--help"));
    }
}
