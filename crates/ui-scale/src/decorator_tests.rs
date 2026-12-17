//! The decorator over the recording fakes (design §8.1, review required tests 2 and 6).

use crate::fake::{self, FakePlatform, FakeWindow, Shared};
use crate::platform::params_to_os;
use crate::{Factor, ScaledPlatform, ScaledWindow};
use gpui::{
    Bounds, Corners, DispatchEventResult, MouseMoveEvent, Pixels, Platform, PlatformInput,
    PlatformWindow, Point, WindowBounds, WindowParams, point, px, size,
};
use std::cell::RefCell;
use std::rc::Rc;

fn wrapped(u: f32) -> (ScaledWindow, Rc<Shared>, Factor) {
    let shared = Rc::new(Shared::default());
    let factor = Factor::new(u);
    let w = ScaledWindow::new(Box::new(FakeWindow(shared.clone())), factor.clone());
    (w, shared, factor)
}

fn bits(v: Pixels) -> u32 {
    f32::from(v).to_bits()
}

fn same_bounds(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    [
        (a.origin.x, b.origin.x),
        (a.origin.y, b.origin.y),
        (a.size.width, b.size.width),
        (a.size.height, b.size.height),
    ]
    .iter()
    .all(|(x, y)| bits(*x) == bits(*y))
}

fn near(a: Pixels, b: f32) -> bool {
    (f32::from(a) - b).abs() < 1e-3
}

/// Required test 2: at 100 % the wrapper returns what the window returns, bit for bit, and every provided method
/// reaches the window (the fake's answers differ from GPUI's defaults, or the call is recorded).
#[test]
fn at_one_the_window_is_forwarded_bit_for_bit() {
    let (mut w, shared, _) = wrapped(1.0);
    let inner = FakeWindow(shared.clone());
    assert_eq!(w.scale_factor().to_bits(), inner.scale_factor().to_bits());
    assert_eq!(w.content_size(), inner.content_size());
    assert!(same_bounds(w.visual_viewport_bounds(), fake::viewport()));
    assert_eq!(w.mouse_position(), fake::mouse());
    assert!(same_bounds(w.bounds(), fake::os_bounds()));
    assert_eq!(
        w.window_bounds(),
        WindowBounds::Fullscreen(fake::os_bounds())
    );
    assert_eq!(
        w.inner_window_bounds(),
        WindowBounds::Maximized(fake::viewport())
    );
    assert_eq!(w.window_decorations(), fake::decorations());
    assert_eq!(w.window_controls(), fake::controls());
    assert_eq!(w.insets(), fake::insets());
    assert!(w.frame_waker().is_some());
    assert!(w.prepare_frame());
    assert!(w.is_maximized() && w.is_active() && w.is_hovered() && w.is_fullscreen());
    assert!(w.is_subpixel_rendering_supported());
    assert_eq!(w.get_title(), "fake title");
    assert_eq!(w.tabbed_windows().map(|t| t.len()), Some(0));
    assert!(w.tab_bar_visible() && w.is_simple_fullscreen());
    assert_eq!(w.native_window_state(), Some(vec![7]));
    assert!(w.can_start_external_drag());
    assert!(
        w.map_window().is_err(),
        "map_window forwarded (the default is Ok)"
    );
    assert_eq!(w.debug_state(), serde_json::json!("fake window"));
    assert!(w.capslock().on);
    assert_eq!(w.modifiers(), gpui::Modifiers::command_shift());
    assert_eq!(w.visibility(), gpui::WindowVisibility::Hidden);
    assert!(matches!(
        w.background_appearance(),
        gpui::WindowBackgroundAppearance::Blurred
    ));
    assert!(matches!(
        w.appearance(),
        gpui::WindowAppearance::VibrantDark
    ));
    w.request_attention();
    w.schedule_frame();
    w.show_character_palette();
    w.titlebar_double_click(true, true);
    w.set_edited(true);
    w.set_document_path(None);
    w.toggle_simple_fullscreen();
    w.merge_all_windows();
    w.move_tab_to_new_window();
    w.toggle_window_tab_overview();
    w.set_tabbing_identifier(None);
    w.restore_native_window_state(&[1]);
    w.request_decorations(gpui::WindowDecorations::Client);
    w.start_window_move();
    w.start_window_resize(gpui::ResizeEdge::Left);
    w.set_app_id("x");
    w.set_title("x");
    w.set_focused_native_view(None);
    w.set_back_enabled(true);
    w.show_soft_keyboard();
    w.hide_soft_keyboard();
    w.play_system_bell();
    w.a11y_update_window_bounds();
    w.on_visual_viewport_changed(Box::new(|| {}));
    w.on_native_view_focused(Box::new(|_| {}));
    w.on_key_down_before_native_view(Box::new(|_| false));
    w.on_button_layout_changed(Box::new(|| {}));
    w.on_move_tab_to_new_window(Box::new(|| {}));
    w.on_merge_all_windows(Box::new(|| {}));
    w.on_select_previous_tab(Box::new(|| {}));
    w.on_select_next_tab(Box::new(|| {}));
    w.on_toggle_tab_bar(Box::new(|| {}));
    w.on_request_frame(Box::new(|_| {}));
    w.set_back_handler(Box::new(|| {}));
    w.a11y_tree_update(accesskit::TreeUpdate {
        nodes: Vec::new(),
        tree: None,
        tree_id: accesskit::TreeId::ROOT,
        focus: accesskit::NodeId(1),
    });
    #[cfg(target_os = "macos")]
    w.set_native_titlebar_visibility(false);
    for name in [
        "request_attention",
        "schedule_frame",
        "show_character_palette",
        "titlebar_double_click",
        "set_edited",
        "set_document_path",
        "toggle_simple_fullscreen",
        "merge_all_windows",
        "move_tab_to_new_window",
        "toggle_window_tab_overview",
        "set_tabbing_identifier",
        "restore_native_window_state",
        "request_decorations",
        "start_window_move",
        "start_window_resize",
        "set_app_id",
        "set_title",
        "set_focused_native_view",
        "set_back_enabled",
        "show_soft_keyboard",
        "hide_soft_keyboard",
        "play_system_bell",
        "a11y_update_window_bounds",
        "a11y_tree_update",
        "on_visual_viewport_changed",
        "on_native_view_focused",
        "on_key_down_before_native_view",
        "on_button_layout_changed",
        "on_move_tab_to_new_window",
        "on_merge_all_windows",
        "on_select_previous_tab",
        "on_select_next_tab",
        "on_toggle_tab_bar",
        "on_request_frame",
        "set_back_handler",
    ] {
        assert!(shared.saw(name), "{name} was not forwarded");
    }
    #[cfg(target_os = "macos")]
    assert!(shared.saw("set_native_titlebar_visibility"));
}

/// Design §8.1: scale × U, content / U, mouse / U, the viewport / U; OS-px getters unchanged; outgoing sizes and
/// points × U; the IME rectangle passed through. A live change of U is seen on the next call.
#[test]
fn the_window_converts_every_crossing() {
    let (mut w, shared, factor) = wrapped(1.25);
    assert_eq!(w.scale_factor(), fake::S * 1.25);
    assert_eq!(w.content_size(), size(px(1200.0), px(720.0)));
    assert_eq!(w.mouse_position(), point(px(240.0), px(120.0)));
    let v = w.visual_viewport_bounds();
    assert!(near(v.origin.y, 24.0) && near(v.size.width, 1200.0) && near(v.size.height, 480.0));
    // OS px stay OS px.
    assert!(same_bounds(w.bounds(), fake::os_bounds()));
    assert_eq!(
        w.window_bounds(),
        WindowBounds::Fullscreen(fake::os_bounds())
    );
    let i = w.insets();
    assert!(near(i.safe_area.top, 24.0) && near(i.ime.bottom, 240.0));
    assert!(near(i.corner_radii.top_left, 12.0));

    w.resize(size(px(800.0), px(400.0)));
    assert_eq!(*shared.resized.borrow(), Some(size(px(1000.0), px(500.0))));
    w.show_window_menu(point(px(10.0), px(20.0)));
    assert_eq!(*shared.last_point.borrow(), Some(point(px(12.5), px(25.0))));
    w.set_client_inset(px(8.0));
    assert_eq!(*shared.last_px.borrow(), Some(px(10.0)));
    w.set_exclusive_zone(px(40.0));
    assert_eq!(*shared.last_px.borrow(), Some(px(50.0)));
    w.set_client_corner_radii(Corners::all(px(4.0)));
    assert_eq!(*shared.last_corners.borrow(), Some(Corners::all(px(5.0))));
    let region = [Bounds::new(
        point(px(4.0), px(8.0)),
        size(px(40.0), px(80.0)),
    )];
    w.set_input_region(Some(&region));
    assert_eq!(
        *shared.last_region.borrow(),
        Some(vec![Bounds::new(
            point(px(5.0), px(10.0)),
            size(px(50.0), px(100.0))
        )])
    );
    w.set_input_region(None);
    assert_eq!(*shared.last_region.borrow(), None);

    // IME: already OS px (ScaledInputHandler), so unchanged; pinned so nobody converts it twice (design §4.3).
    let ime = Bounds::new(point(px(101.0), px(57.0)), size(px(2.0), px(18.0)));
    w.update_ime_position(ime);
    assert_eq!(*shared.ime.borrow(), Some(ime));

    // macOS traffic lights: passed through (review M2; the app computes OS px).
    #[cfg(target_os = "macos")]
    {
        w.set_traffic_light_position(point(px(16.0), px(14.0)));
        assert_eq!(*shared.last_point.borrow(), Some(point(px(16.0), px(14.0))));
    }

    // Callbacks: input, resize, native-view hit test and insets arrive converted.
    let got: Rc<RefCell<Option<Point<Pixels>>>> = Rc::default();
    let g = got.clone();
    w.on_input(Box::new(move |e| {
        if let PlatformInput::MouseMove(m) = e {
            *g.borrow_mut() = Some(m.position);
        }
        DispatchEventResult::default()
    }));
    shared.fire(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(500.0), px(250.0)),
        ..Default::default()
    }));
    assert_eq!(*got.borrow(), Some(point(px(400.0), px(200.0))));
    type Resized = Option<(gpui::Size<Pixels>, f32)>;
    let resized: Rc<RefCell<Resized>> = Rc::default();
    let r = resized.clone();
    w.on_resize(Box::new(move |s, f| *r.borrow_mut() = Some((s, f))));
    (shared.on_resize.borrow_mut().as_mut().expect("registered"))(size(px(1000.0), px(500.0)), 2.0);
    assert_eq!(*resized.borrow(), Some((size(px(800.0), px(400.0)), 2.5)));
    let hit: Rc<RefCell<Option<Point<Pixels>>>> = Rc::default();
    let h = hit.clone();
    w.on_hit_test_native_view(Box::new(move |p| {
        *h.borrow_mut() = Some(p);
        None
    }));
    (shared
        .on_hit_native
        .borrow_mut()
        .as_mut()
        .expect("registered"))(point(px(50.0), px(25.0)));
    assert_eq!(*hit.borrow(), Some(point(px(40.0), px(20.0))));
    let ins: Rc<RefCell<Option<gpui::WindowInsets>>> = Rc::default();
    let i2 = ins.clone();
    w.on_insets_changed(Box::new(move |i| *i2.borrow_mut() = Some(i)));
    (shared.on_insets.borrow_mut().as_mut().expect("registered"))(fake::insets());
    assert!(near(
        ins.borrow().as_ref().expect("insets").safe_area.left,
        24.0
    ));

    // A live change: the next call sees it, including callbacks registered before.
    factor.set(2.0);
    assert_eq!(w.scale_factor(), fake::S * 2.0);
    assert_eq!(w.content_size(), size(px(750.0), px(450.0)));
    shared.fire(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(500.0), px(250.0)),
        ..Default::default()
    }));
    assert_eq!(*got.borrow(), Some(point(px(250.0), px(125.0))));
    factor.set(1.0);
    assert_eq!(w.content_size(), fake::content());
    assert_eq!(w.scale_factor().to_bits(), fake::S.to_bits());
}

/// The device viewport GPUI derives, (k / U) × (S × U), stays within a thousandth of a device pixel of the drawable
/// k × S for every whole width (review M3: GPUI rounds there, so this is harmless; pinned here).
#[test]
fn the_device_viewport_matches_the_drawable() {
    for s in [1.0f32, 1.25, 1.5, 1.75, 2.0] {
        for step in crate::STEPS {
            let u = f32::from(step) / 100.0;
            for k in (100..=8000u32).step_by(7) {
                let k = k as f32;
                let layout = f32::from(crate::to_layout(px(k), u));
                let device = layout * (s * u);
                assert!((device - k * s).abs() < 2e-3, "{k} {s} {u}");
                // Away from a half pixel (where either rounding is as good), GPUI's rounding picks the same pixel.
                if ((k * s).fract() - 0.5).abs() > 1e-2 {
                    assert_eq!(device.round(), (k * s).round(), "{k} {s} {u}");
                }
            }
        }
    }
}

/// Design §8.1: `open_window` turns the minimum size into OS px; the bounds and the traffic-light position are OS px
/// already and pass unchanged (review M2).
#[test]
fn window_params_convert_only_the_minimum_size() {
    let bounds = Bounds::new(point(px(10.0), px(20.0)), size(px(1180.0), px(760.0)));
    let lights = point(px(12.0), px(10.0));
    let params = |min| WindowParams {
        bounds,
        titlebar: Some(gpui::TitlebarOptions {
            title: None,
            appears_transparent: true,
            traffic_light_position: Some(lights),
        }),
        kind: gpui::WindowKind::Normal,
        is_movable: true,
        app_owns_titlebar_drag: false,
        is_resizable: true,
        is_minimizable: true,
        focus: true,
        show: true,
        icon: None,
        display_id: None,
        app_id: None,
        window_min_size: min,
        #[cfg(target_os = "macos")]
        tabbing_identifier: None,
        #[cfg(target_os = "macos")]
        use_display_p3: false,
    };
    let p = params_to_os(params(Some(size(px(480.0), px(300.0)))), 1.5);
    assert_eq!(p.window_min_size, Some(size(px(720.0), px(450.0))));
    assert!(same_bounds(p.bounds, bounds));
    assert_eq!(
        p.titlebar.and_then(|t| t.traffic_light_position),
        Some(lights)
    );
    let p = params_to_os(params(Some(size(px(480.0), px(300.0)))), 1.0);
    assert_eq!(p.window_min_size, Some(size(px(480.0), px(300.0))));
    assert_eq!(params_to_os(params(None), 2.0).window_min_size, None);
}

/// Required test 2 for the platform: provided methods reach the real platform (sentinels and recorded calls),
/// including the ones the review names (compositor name for the X11 open mode, the macOS keychain's atomic write).
#[test]
fn the_platform_forwards_its_provided_methods() {
    let inner = Rc::new(FakePlatform::default());
    let p = ScaledPlatform::new(inner.clone(), Factor::new(1.5));
    assert_eq!(p.compositor_name(), "fake-compositor");
    assert_eq!(p.text_scale_factor(), 1.5);
    assert!(p.is_screen_capture_supported());
    assert_eq!(p.window_stack().map(|s| s.len()), Some(0));
    assert_eq!(p.debug_state(), serde_json::json!("fake platform"));
    assert!(p.can_select_mixed_files_and_dirs() && p.is_cursor_visible());
    assert!(matches!(
        p.window_appearance(),
        gpui::WindowAppearance::Light
    ));
    let clip = gpui::block_on(p.read_from_clipboard_async());
    assert_eq!(
        clip.ok().flatten().and_then(|c| c.text()),
        Some("async".to_string())
    );
    #[cfg(target_os = "macos")]
    assert!(gpui::block_on(p.write_credentials_if_not_exists("u", "n", b"x")).is_ok_and(|w| w));
    p.set_activation_policy(gpui::ActivationPolicy::Regular);
    p.set_window_appearance(None);
    p.perform_dock_menu_action(1);
    p.add_recent_document(std::path::Path::new("/x"));
    p.set_app_identity("id", "name");
    p.on_power_mode_change(Box::new(|| {}));
    p.on_text_scale_factor_change(Box::new(|| {}));
    p.on_app_lifecycle(Box::new(|_| {}));
    p.on_memory_warning(Box::new(|| {}));
    p.quit();
    for name in [
        "set_activation_policy",
        "set_window_appearance",
        "perform_dock_menu_action",
        "add_recent_document",
        "set_app_identity",
        "on_power_mode_change",
        "on_text_scale_factor_change",
        "on_app_lifecycle",
        "on_memory_warning",
        "quit",
    ] {
        assert!(inner.saw(name), "{name} was not forwarded");
    }
}
