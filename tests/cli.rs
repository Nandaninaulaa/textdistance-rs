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
