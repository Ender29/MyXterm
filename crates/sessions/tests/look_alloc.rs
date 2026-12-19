//! Issue #330 (constitution §4): what a terminal pane reads from this crate on every frame to decide whether its
//! palette must be rebuilt allocates nothing: the labels generation and a session's "Background tint: None".

#[global_allocator]
static GLOBAL: myxterm_alloc_count::Counting = myxterm_alloc_count::Counting;

use myxterm_sessions::env_labels;
use myxterm_sessions::look::Look;
use std::hint::black_box;

#[test]
fn the_per_frame_reads_allocate_nothing() {
    let mut serial = myxterm_alloc_count::serial();
    let mut look = Look::default();
    look.set_tint_off(true);
    let plain = Look::default();
    // Warm-up.
    black_box(env_labels::generation());
    let n = myxterm_alloc_count::count(&mut serial, || {
        for _ in 0..1000 {
            black_box(env_labels::generation());
            black_box(black_box(&look).tint_off());
            black_box(black_box(&plain).tint_off());
            black_box(black_box(&plain).is_empty());
        }
    });
    assert!(n.is_zero(), "{n}");
}
