//! SPECS.md section 13.1: the command line of `mech-game`.

use std::ffi::OsString;
use std::path::PathBuf;

use super::{BenchScene, Options, Usage, parse};

const DEBUG_BUILD: bool = true;
const RELEASE_BUILD: bool = false;

fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

fn release(words: &[&str]) -> Result<Options, Usage> {
    parse(args(words), RELEASE_BUILD)
}

fn debug(words: &[&str]) -> Result<Options, Usage> {
    parse(args(words), DEBUG_BUILD)
}

#[test]
fn no_options_gives_the_defaults() {
    let options = release(&[]).expect("no options is a valid command line");
    assert_eq!(options.instance, "main");
    assert_eq!(options.log_dir, None);
    assert!(!options.debug_tools);
    assert_eq!(options.corrupt_tick, None);
    assert_eq!(options.bench_scene, None);
    assert!(!options.bench_camera);
    assert_eq!(options.replay, None);
}

#[test]
fn instance_names_this_running_copy() {
    let options = release(&["--instance", "left-2"]).expect("letters, digits and hyphens");
    assert_eq!(options.instance, "left-2");
}

#[test]
fn an_instance_name_with_other_characters_is_refused() {
    for name in ["a b", "a_b", "a.b", "", "näme", "a/b"] {
        assert_eq!(
            release(&["--instance", name]),
            Err(Usage::InstanceName),
            "{name:?}"
        );
    }
}

#[test]
fn log_dir_is_taken_as_given() {
    let options = release(&["--log-dir", "some folder/logs"]).expect("a folder");
    assert_eq!(options.log_dir, Some(PathBuf::from("some folder/logs")));
}

#[test]
fn debug_turns_the_debug_tools_on_in_a_release_build() {
    assert!(release(&["--debug"]).expect("--debug").debug_tools);
    assert!(!release(&[]).expect("nothing").debug_tools);
}

#[test]
fn the_debug_tools_are_always_on_in_a_debug_build() {
    assert!(debug(&[]).expect("nothing").debug_tools);
    assert!(debug(&["--debug"]).expect("--debug").debug_tools);
}

#[test]
fn debug_corrupt_needs_the_debug_tools() {
    assert_eq!(
        release(&["--debug-corrupt", "40"]),
        Err(Usage::CorruptWithoutDebugTools)
    );
    let with_flag = release(&["--debug", "--debug-corrupt", "40"]).expect("with --debug");
    assert_eq!(with_flag.corrupt_tick, Some(40));
    let flag_after = release(&["--debug-corrupt", "40", "--debug"]).expect("order is free");
    assert_eq!(flag_after.corrupt_tick, Some(40));
    let debug_build = debug(&["--debug-corrupt", "0"]).expect("a debug build");
    assert_eq!(debug_build.corrupt_tick, Some(0));
}

#[test]
fn a_tick_that_is_not_a_number_is_not_understood() {
    for tick in ["soon", "-1", "1.5", "", "99999999999"] {
        assert_eq!(
            debug(&["--debug-corrupt", tick]),
            Err(Usage::NotUnderstood),
            "{tick:?}"
        );
    }
}

#[test]
fn the_only_bench_scene_is_duel_2000() {
    let options = release(&["--bench-scene", "duel-2000"]).expect("the scene");
    assert_eq!(options.bench_scene, Some(BenchScene::Duel2000));
    assert!(!options.bench_camera);
    assert_eq!(
        release(&["--bench-scene", "duel-4000"]),
        Err(Usage::UnknownScene)
    );
}

#[test]
fn bench_camera_needs_a_bench_scene() {
    assert_eq!(
        release(&["--bench-camera"]),
        Err(Usage::CameraWithoutScene)
    );
    let options =
        release(&["--bench-camera", "--bench-scene", "duel-2000"]).expect("order is free");
    assert!(options.bench_camera);
}

#[test]
fn replay_takes_a_file() {
    let options = release(&["--replay", "match.mgm"]).expect("a file");
    assert_eq!(options.replay, Some(PathBuf::from("match.mgm")));
}

#[test]
fn an_option_that_is_not_understood_is_refused() {
    for words in [
        &["--help"][..],
        &["-h"],
        &["--fullscreen"],
        &["match.mgm"],
        &["--instance=main"],
        &["--debug", "extra"],
    ] {
        assert_eq!(release(words), Err(Usage::NotUnderstood), "{words:?}");
    }
}

#[test]
fn an_option_without_its_value_is_not_understood() {
    for option in [
        "--instance",
        "--log-dir",
        "--debug-corrupt",
        "--bench-scene",
        "--replay",
    ] {
        assert_eq!(debug(&[option]), Err(Usage::NotUnderstood), "{option}");
    }
    assert_eq!(release(&["--log-dir", ""]), Err(Usage::NotUnderstood));
    assert_eq!(release(&["--replay", ""]), Err(Usage::NotUnderstood));
}

#[test]
fn every_option_together() {
    let options = release(&[
        "--instance",
        "two",
        "--log-dir",
        "logs",
        "--debug",
        "--debug-corrupt",
        "7",
        "--bench-scene",
        "duel-2000",
        "--bench-camera",
        "--replay",
        "a.mgm",
    ])
    .expect("every option of section 13.1");
    assert_eq!(
        options,
        Options {
            instance: "two".to_string(),
            log_dir: Some(PathBuf::from("logs")),
            debug_tools: true,
            corrupt_tick: Some(7),
            bench_scene: Some(BenchScene::Duel2000),
            bench_camera: true,
            replay: Some(PathBuf::from("a.mgm")),
        }
    );
}

#[test]
fn every_usage_case_exits_with_status_2() {
    assert_eq!(super::USAGE_STATUS, 2);
}

#[test]
fn the_usage_text_names_every_option() {
    for option in [
        "--instance",
        "--log-dir",
        "--debug",
        "--debug-corrupt",
        "--bench-scene",
        "--bench-camera",
        "--replay",
        "duel-2000",
    ] {
        assert!(super::USAGE.contains(option), "{option}");
    }
}
