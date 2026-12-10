//! The shape of the interface of `gamelog`. This test passes by compiling;
//! it calls no placeholder.

use gamelog::GameLog;

/// Section 5.3: the worker thread hands the finished report to the log while
/// the main thread writes events to it.
#[test]
fn the_log_can_be_shared_between_threads() {
    fn shared_between_threads<T: Send + Sync>() {}
    shared_between_threads::<GameLog>();
}
