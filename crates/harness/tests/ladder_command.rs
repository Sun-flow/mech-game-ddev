//! `mech-harness ladder [--seeds N]` (SPECS.md section 13.5): "plays duels
//! between every two of the four builders `random`, `easy`, `medium` and
//! `hard` ... It prints one table in Markdown and nothing else."

mod common;

use common::{harness, stdout_of, usage_of};

/// The builders, in the order of the table's rows and columns.
const BUILDERS: [&str; 4] = ["random", "easy", "medium", "hard"];

/// A cell that is not on the diagonal, `62.5% (3)`: the share in tenths of
/// a percent and the draws.
fn cell(text: &str) -> (u32, u32) {
    let (share, draws) = text.split_once("% (").expect("a share, then the draws");
    let (whole, tenth) = share.split_once('.').expect("one decimal");
    assert_eq!(tenth.len(), 1, "{text}");
    let draws = draws.strip_suffix(')').expect("the draws in brackets");
    (
        whole.parse::<u32>().expect("a number") * 10 + tenth.parse::<u32>().expect("a digit"),
        draws.parse().expect("a number"),
    )
}

/// AC105: "`mech-harness ladder` prints the same table twice." With one
/// seed a pair plays two matches, "once with either one in slot 0"; the
/// table has "a row and a column for each builder, in the order above, the
/// first column holding the row's name", and "a builder's cell against
/// itself is `-`".
#[test]
fn ac105_ladder_prints_the_same_table_twice() {
    // "It prints one table in Markdown and nothing else."
    let output = harness(&["ladder", "--seeds", "1"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let first = String::from_utf8(output.stdout).expect("the output is text");
    let second = stdout_of(&["ladder", "--seeds", "1"]);
    assert_eq!(first, second);

    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines.len(), 6, "{first}");
    assert!(
        first.ends_with("|\n") && !first.ends_with("\n\n"),
        "{first}"
    );
    assert_eq!(lines[0], "| | random | easy | medium | hard |");
    assert_eq!(lines[1], "| --- | --- | --- | --- | --- |");
    let rows: Vec<Vec<&str>> = lines[2..]
        .iter()
        .map(|line| {
            let line = line.strip_prefix("| ").expect("a row");
            let line = line.strip_suffix(" |").expect("a row");
            line.split(" | ").collect()
        })
        .collect();
    for (r, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), 5, "{first}");
        assert_eq!(row[0], BUILDERS[r]);
        assert_eq!(row[r + 1], "-");
    }
    // "A cell holds the row's share of its 2N matches against the column
    // that the row won ... then the pair's draws in brackets": of a pair's
    // two matches each is won by one of them or drawn.
    for r in 0..4 {
        for c in (0..4).filter(|c| *c != r) {
            let (share, draws) = cell(rows[r][c + 1]);
            let (other, same_draws) = cell(rows[c][r + 1]);
            assert_eq!(draws, same_draws, "{first}");
            assert!([0, 500, 1_000].contains(&share), "{first}");
            assert_eq!(share + other + draws * 500, 1_000, "{first}");
        }
    }
}

/// Section 13.5: "`--seeds 0`, a value that is not a decimal number and any
/// other argument are arguments not understood", and `--seeds` is given
/// once (section 13.1: status 2 after the usage text).
#[test]
fn section_13_1_ladder_with_arguments_it_does_not_understand_gives_status_2() {
    let cases: [&[&str]; 8] = [
        &["ladder", "--seeds"],
        &["ladder", "--seeds", "0"],
        &["ladder", "--seeds", "x"],
        &["ladder", "--seeds", "-1"],
        &["ladder", "--seeds", "1", "--seeds", "1"],
        &["ladder", "--seeds", "1", "more"],
        &["ladder", "--rounds", "1"],
        &["ladder", "1"],
    ];
    for args in cases {
        let usage = usage_of(args);
        assert!(usage.contains("mech-harness ladder [--seeds N]"), "{usage}");
    }
}
