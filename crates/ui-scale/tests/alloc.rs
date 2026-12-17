//! Design §8.1 / review M7: the decorator's per-event and per-frame paths allocate nothing. Steady state: 10,000
//! wrapped input events (every geometry-carrying kind) and 10,000 draws through a `ScaledWindow` at 125 %.

#[global_allocator]
static GLOBAL: myxterm_alloc_count::Counting = myxterm_alloc_count::Counting;

#[path = "../src/fake.rs"]
mod fake;

use gpui::{
    DispatchEventResult, MouseButton, MouseDownEvent, MouseMoveEvent, PlatformInput,
    PlatformWindow, Scene, ScrollDelta, ScrollEvent, point, px,
};
use myxterm_ui_scale::{Factor, ScaledWindow};
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn events_and_draws_through_the_decorator_allocate_nothing() {
    let mut serial = myxterm_alloc_count::serial();
    let shared = Rc::new(fake::Shared::default());
    let w = ScaledWindow::new(
        Box::new(fake::FakeWindow(shared.clone())),
        Factor::new(1.25),
    );
    let seen = Rc::new(Cell::new(0.0f32));
    let s = seen.clone();
    w.on_input(Box::new(move |e| {
        if let PlatformInput::MouseMove(m) = &e {
            s.set(f32::from(m.position.x));
        }
        DispatchEventResult::default()
    }));
    let scene = Scene::default();
    let events = |i: usize| {
        let at = point(px(i as f32), px(10.0));
        match i % 3 {
            0 => PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                ..Default::default()
            }),
            1 => PlatformInput::Scroll(ScrollEvent {
                position: at,
                delta: ScrollDelta::Pixels(point(px(0.0), px(4.0))),
                ..Default::default()
            }),
            _ => PlatformInput::MouseDown(MouseDownEvent {
                position: at,
                button: MouseButton::Left,
                ..Default::default()
            }),
        }
    };
    // Warm up.
    for i in 0..100 {
        shared.fire(events(i));
        w.draw(&scene);
    }
    let n = myxterm_alloc_count::count(&mut serial, || {
        for i in 0..10_000 {
            shared.fire(events(i));
            w.draw(&scene);
            std::hint::black_box(w.scale_factor());
            std::hint::black_box(w.content_size());
            std::hint::black_box(w.mouse_position());
        }
    });
    assert!(n.is_zero(), "{n}");
    assert_eq!(shared.draws.get(), 10_100);
    assert_eq!(seen.get(), 9_999.0 / 1.25);
}
