use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tpsr3700"))
        .arg("--no-print")
        .args(args)
        .output()
        .expect("run tpsr3700")
}

fn assert_error(output: Output, message: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
}

#[test]
fn rejects_two_lines_on_four_mm_with_or_without_fixed_length() {
    for length in [&[][..], &["--max-tape-length-mm", "50"][..]] {
        for text in ["A\\nB", "A\nB"] {
            let mut args = vec!["--tape-mm", "4", "--skip-preview", text];
            args.extend_from_slice(length);
            assert_error(run(&args), "4 mm tape supports at most 1 line");
        }
    }
}

#[test]
fn rejects_margins_that_leave_no_printable_dots() {
    for preview in [&[][..], &["--skip-preview"][..]] {
        for (top, bottom) in [("0", "41"), ("2", "38")] {
            let mut args = vec![
                "--tape-mm",
                "4",
                "--top-margin",
                top,
                "--bottom-margin",
                bottom,
                "A",
            ];
            args.extend_from_slice(preview);
            assert_error(run(&args), "must total less than 40 dots on 4 mm tape");
        }
    }
}

#[test]
fn accepts_one_line_on_four_mm_and_two_on_six_mm() {
    for (width, text) in [("4", "A"), ("6", "A\\nB")] {
        let output = run(&["--tape-mm", width, "--skip-preview", text]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
