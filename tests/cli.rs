#![cfg(feature = "cli")]

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_textdistance"))
        .args(args)
        .output()
        .expect("textdistance should start")
}

#[test]
fn every_subcommand_prints_a_number() {
    let commands = [
        "hamming",
        "levenshtein",
        "damerau-levenshtein",
        "jaro",
        "jaro-winkler",
        "str-cmp95",
        "mlipns",
        "needleman-wunsch",
        "smith-waterman",
        "gotoh",
        "jaccard",
        "sorensen",
        "tversky",
        "overlap",
        "cosine",
        "tanimoto",
        "monge-elkan",
        "bag",
        "lcsseq",
        "lcsstr",
        "ratcliff-obershelp",
        "prefix",
        "postfix",
        "length",
        "identity",
        "matrix",
        "mra",
        "editex",
        "arith-ncd",
        "rle-ncd",
        "bwtrle-ncd",
        "sqrt-ncd",
        "entropy-ncd",
        "bz2-ncd",
        "lzma-ncd",
        "zlib-ncd",
    ];
    for command in commands {
        let output = run(&[command, "test", "text"]);
        assert!(
            output.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.trim().parse::<f64>().is_ok(),
            "{command}: {stdout:?}"
        );
    }
}

#[test]
fn known_distances_are_printed() {
    for (args, expected) in [
        (["hamming", "test", "text"], "1"),
        (["levenshtein", "kitten", "sitting"], "3"),
    ] {
        let output = run(&args);
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
    }
}

#[test]
fn unknown_subcommand_is_a_usage_error() {
    let output = run(&["not-a-command", "a", "b"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}

#[test]
fn vector_subcommands_print_expected_distances() {
    let cases: &[(&[&str], f64)] = &[
        (&["euclidean", "1,2", "3,4"], 8.0_f64.sqrt()),
        (&["euclidean", "--squared", "1,2", "3,4"], 8.0),
        (&["manhattan", "1,2", "3,4"], 4.0),
        (&["manhattan", "-1, 2e0", "3,-4"], 10.0),
        (&["chebyshev", "1,2", "3,4"], 2.0),
        (&["minkowski", "1,2", "3,4"], 8.0_f64.sqrt()),
        (&["minkowski", "--p", "3", "1,2", "3,4"], 16.0_f64.cbrt()),
        (
            &["minkowski", "--weight", "2", "1,2", "3,4"],
            2.0 * 8.0_f64.sqrt(),
        ),
        (&["correlation", "1,2,3", "3,2,1"], 2.0),
        (&["kulsinski", "1,0", "0,1"], 1.0),
        (
            &["mahalanobis", "--covariance", "4,0;0,1", "0,0", "4,3"],
            13.0_f64.sqrt(),
        ),
        (
            &["mahalanobis", "--covariance", "2,1;1,2", "0,0", "1,1"],
            (2.0_f64 / 3.0).sqrt(),
        ),
    ];
    for (args, expected) in cases {
        let output = run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let actual: f64 = String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(
            (actual - expected).abs() < 1e-10,
            "{args:?}: {actual} != {expected}"
        );
    }
}

fn assert_usage_error(args: &[&str], message: &str) {
    let output = run(args);
    assert_eq!(output.status.code(), Some(2), "{args:?}");
    assert!(output.stdout.is_empty(), "{args:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "{args:?}: {stderr}");
    assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
}

#[test]
fn vector_length_mismatches_are_usage_errors() {
    for command in [
        "euclidean",
        "manhattan",
        "chebyshev",
        "minkowski",
        "correlation",
        "kulsinski",
    ] {
        assert_usage_error(&[command, "1,2", "3"], "same length");
    }
    assert_usage_error(
        &["mahalanobis", "--covariance", "1,0;0,1", "1,2", "3"],
        "same length",
    );
}

#[test]
fn invalid_vector_inputs_and_options_are_usage_errors() {
    for input in ["", "1,", "1,,2", "hello,2"] {
        assert_usage_error(&["euclidean", input, "1,2"], "must be a number");
    }
    for input in ["NaN,2", "inf,2", "1e999,2"] {
        assert_usage_error(&["euclidean", input, "1,2"], "must be finite");
    }
    assert_usage_error(&["euclidean", "1e200,2", "0,0"], "not finite");
    assert_usage_error(&["minkowski", "--p", "0.5", "1,2", "3,4"], "at least 1");
    assert_usage_error(&["minkowski", "--p", "NaN", "1,2", "3,4"], "at least 1");
    assert_usage_error(&["minkowski", "--weight", "0", "1,2", "3,4"], "positive");
    for (matrix, message) in [
        ("1", "must be 2x2"),
        ("1,0;1,1", "must be symmetric"),
        ("1,1;1,1", "positive definite"),
        ("1,2;2,1", "positive definite"),
        ("1,NaN;0,1", "must be finite"),
    ] {
        assert_usage_error(
            &["mahalanobis", "--covariance", matrix, "1,2", "3,4"],
            message,
        );
    }
    assert_usage_error(&["mahalanobis", "1,2", "3,4"], "--covariance");
}
