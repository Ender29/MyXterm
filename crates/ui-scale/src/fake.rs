//! Test doubles: a recording `PlatformWindow` and `Platform`. Each provided method the decorator must forward either
//! returns a value that differs from GPUI's default (a sentinel) or records its name, so a test can tell "forwarded"
//! from "fell back to the default". Methods no test needs are `unimplemented!()`.
//!
//! Shared by the unit tests and `tests/alloc.rs` (included there with `#[path]`), so it uses only GPUI's public API.

#![allow(dead_code, clippy::unimplemented, clippy::type_complexity)]

use futures::channel::oneshot;
use gpui::{
    A11yCallbacks, Action, ActivationPolicy, ActivityGuard, AnyWindowHandle, BackgroundExecutor,
    Bounds, Capslock, ClipboardItem, Corners, CursorStyle, Decorations, DispatchEventResult, Edges,
    ExternalDragPayload, ForegroundExecutor, GpuSpecs, Keymap, Menu, MenuItem, Modifiers,
    NativeViewId, PathPromptOptions, Pixels, Platform, PlatformAtlas, PlatformDisplay,
    PlatformInfo, PlatformInput, PlatformInputHandler, PlatformKeyboardLayout,
    PlatformKeyboardMapper, PlatformTextSystem, PlatformWindow, Point, PromptButton, PromptLevel,
    RequestFrameOptions, ResizeEdge, Scene, Size, SystemWindowTab, Task, ThermalState, Tiling,
    WindowAppearance, WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowControls,
    WindowDecorations, WindowInsets, WindowParams, WindowVisibility, point, px, size,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

pub type Log = Rc<RefCell<Vec<String>>>;

type InputCallback = Box<dyn FnMut(PlatformInput) -> DispatchEventResult>;

/// What the fake window was given, for the tests to inspect and fire.
#[derive(Default)]
pub struct Shared {
    pub log: Log,
    pub on_input: RefCell<Option<InputCallback>>,
    pub on_resize: RefCell<Option<Box<dyn FnMut(Size<Pixels>, f32)>>>,
    pub on_hit_native: RefCell<Option<Box<dyn FnMut(Point<Pixels>) -> Option<NativeViewId>>>>,
    pub on_insets: RefCell<Option<Box<dyn FnMut(WindowInsets)>>>,
    pub draws: Cell<u64>,
    pub resized: RefCell<Option<Size<Pixels>>>,
    pub last_point: RefCell<Option<Point<Pixels>>>,
    pub last_px: RefCell<Option<Pixels>>,
    pub last_corners: RefCell<Option<Corners<Pixels>>>,
    pub last_region: RefCell<Option<Vec<Bounds<Pixels>>>>,
    pub ime: RefCell<Option<Bounds<Pixels>>>,
}

impl Shared {
    fn note(&self, what: &str) {
        self.log.borrow_mut().push(what.to_string());
    }

    pub fn saw(&self, what: &str) -> bool {
        self.log.borrow().iter().any(|l| l == what)
    }

    /// Fires the registered input callback as the OS backend would.
    pub fn fire(&self, input: PlatformInput) -> DispatchEventResult {
        let mut cb = self.on_input.borrow_mut();
        (cb.as_mut().expect("on_input registered"))(input)
    }
}

/// The OS-side numbers the fake reports.
pub const S: f32 = 1.5;
pub fn content() -> Size<Pixels> {
    size(px(1500.0), px(900.0))
}
pub fn os_bounds() -> Bounds<Pixels> {
    Bounds::new(point(px(30.0), px(40.0)), size(px(1500.0), px(930.0)))
}
pub fn viewport() -> Bounds<Pixels> {
    Bounds::new(point(px(0.0), px(30.0)), size(px(1500.0), px(600.0)))
}
pub fn mouse() -> Point<Pixels> {
    point(px(300.0), px(150.0))
}
pub fn insets() -> WindowInsets {
    WindowInsets {
        safe_area: Edges::all(px(30.0)),
        ime: Edges {
            bottom: px(300.0),
            ..Edges::default()
        },
        corner_radii: Corners::all(px(15.0)),
    }
}
pub fn decorations() -> Decorations {
    Decorations::Client {
        tiling: Tiling {
            top: true,
            left: false,
            right: true,
            bottom: false,
        },
    }
}
pub fn controls() -> WindowControls {
    WindowControls {
        fullscreen: false,
        maximize: false,
        minimize: true,
        window_menu: false,
    }
}

pub struct FakeWindow(pub Rc<Shared>);

impl HasWindowHandle for FakeWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

impl HasDisplayHandle for FakeWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

impl PlatformWindow for FakeWindow {
    fn bounds(&self) -> Bounds<Pixels> {
        os_bounds()
    }
    fn is_maximized(&self) -> bool {
        true
    }
    fn window_bounds(&self) -> WindowBounds {
        WindowBounds::Fullscreen(os_bounds())
    }
    fn content_size(&self) -> Size<Pixels> {
        content()
    }
    fn visual_viewport_bounds(&self) -> Bounds<Pixels> {
        viewport()
    }
    fn on_visual_viewport_changed(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_visual_viewport_changed");
    }
    fn prepare_frame(&self) -> bool {
        true
    }
    fn resize(&mut self, size: Size<Pixels>) {
        *self.0.resized.borrow_mut() = Some(size);
    }
    fn scale_factor(&self) -> f32 {
        S
    }
    fn appearance(&self) -> WindowAppearance {
        WindowAppearance::VibrantDark
    }
    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }
    fn mouse_position(&self) -> Point<Pixels> {
        mouse()
    }
    fn modifiers(&self) -> Modifiers {
        Modifiers::command_shift()
    }
    fn capslock(&self) -> Capslock {
        Capslock { on: true }
    }
    fn set_input_handler(&mut self, _: PlatformInputHandler) {
        self.0.note("set_input_handler");
    }
    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        None
    }
    fn set_text_input_configuration(&mut self, _: gpui::TextInputConfiguration) {
        self.0.note("set_text_input_configuration");
    }
    fn prompt(
        &self,
        _: PromptLevel,
        _: &str,
        _: Option<&str>,
        _: &[PromptButton],
    ) -> Option<oneshot::Receiver<usize>> {
        None
    }
    fn activate(&self) {
        self.0.note("activate");
    }
    fn request_attention(&self) {
        self.0.note("request_attention");
    }
    fn is_active(&self) -> bool {
        true
    }
    fn visibility(&self) -> WindowVisibility {
        WindowVisibility::Hidden
    }
    fn is_hovered(&self) -> bool {
        true
    }
    fn background_appearance(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Blurred
    }
    fn set_title(&mut self, _: &str) {
        self.0.note("set_title");
    }
    fn set_background_appearance(&self, _: WindowBackgroundAppearance) {}
    fn minimize(&self) {}
    fn zoom(&self) {}
    fn toggle_fullscreen(&self) {}
    fn is_fullscreen(&self) -> bool {
        true
    }
    fn debug_state(&self) -> serde_json::Value {
        serde_json::json!("fake window")
    }
    fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        Some(Rc::new(|| {}))
    }
    fn on_request_frame(&self, _: Box<dyn FnMut(RequestFrameOptions)>) {
        self.0.note("on_request_frame");
    }
    fn on_input(&self, callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>) {
        *self.0.on_input.borrow_mut() = Some(callback);
    }
    fn on_active_status_change(&self, _: Box<dyn FnMut(bool)>) {}
    fn on_visibility_change(&self, _: Box<dyn FnMut(WindowVisibility)>) {}
    fn on_hover_status_change(&self, _: Box<dyn FnMut(bool)>) {}
    fn on_resize(&self, callback: Box<dyn FnMut(Size<Pixels>, f32)>) {
        *self.0.on_resize.borrow_mut() = Some(callback);
    }
    fn on_moved(&self, _: Box<dyn FnMut()>) {}
    fn on_display_changed(&self, _: Box<dyn FnMut()>) {}
    fn on_should_close(&self, _: Box<dyn FnMut() -> bool>) {}
    fn on_hit_test_window_control(&self, _: Box<dyn FnMut() -> Option<WindowControlArea>>) {}
    fn on_close(&self, _: Box<dyn FnOnce()>) {}
    fn set_focused_native_view(&self, _: Option<NativeViewId>) {
        self.0.note("set_focused_native_view");
    }
    fn on_hit_test_native_view(
        &self,
        callback: Box<dyn FnMut(Point<Pixels>) -> Option<NativeViewId>>,
    ) {
        *self.0.on_hit_native.borrow_mut() = Some(callback);
    }
    fn on_native_view_focused(&self, _: Box<dyn FnMut(NativeViewId)>) {
        self.0.note("on_native_view_focused");
    }
    fn on_key_down_before_native_view(&self, _: Box<dyn FnMut(gpui::KeyDownEvent) -> bool>) {
        self.0.note("on_key_down_before_native_view");
    }
    fn on_appearance_changed(&self, _: Box<dyn FnMut()>) {}
    fn on_button_layout_changed(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_button_layout_changed");
    }
    fn draw(&self, _: &Scene) {
        self.0.draws.set(self.0.draws.get() + 1);
    }
    fn schedule_frame(&self) {
        self.0.note("schedule_frame");
    }
    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        unimplemented!()
    }
    fn is_subpixel_rendering_supported(&self) -> bool {
        true
    }
    fn get_title(&self) -> String {
        "fake title".into()
    }
    fn tabbed_windows(&self) -> Option<Vec<SystemWindowTab>> {
        Some(Vec::new())
    }
    fn tab_bar_visible(&self) -> bool {
        true
    }
    fn set_edited(&mut self, _: bool) {
        self.0.note("set_edited");
    }
    fn set_document_path(&self, _: Option<&Path>) {
        self.0.note("set_document_path");
    }
    fn toggle_simple_fullscreen(&self) {
        self.0.note("toggle_simple_fullscreen");
    }
    fn is_simple_fullscreen(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn set_traffic_light_position(&self, position: Point<Pixels>) {
        *self.0.last_point.borrow_mut() = Some(position);
    }
    #[cfg(target_os = "macos")]
    fn set_native_titlebar_visibility(&self, _: bool) {
        self.0.note("set_native_titlebar_visibility");
    }
    fn show_character_palette(&self) {
        self.0.note("show_character_palette");
    }
    fn titlebar_double_click(&self, _: bool, _: bool) {
        self.0.note("titlebar_double_click");
    }
    fn on_move_tab_to_new_window(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_move_tab_to_new_window");
    }
    fn on_merge_all_windows(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_merge_all_windows");
    }
    fn on_select_previous_tab(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_select_previous_tab");
    }
    fn on_select_next_tab(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_select_next_tab");
    }
    fn on_toggle_tab_bar(&self, _: Box<dyn FnMut()>) {
        self.0.note("on_toggle_tab_bar");
    }
    fn merge_all_windows(&self) {
        self.0.note("merge_all_windows");
    }
    fn move_tab_to_new_window(&self) {
        self.0.note("move_tab_to_new_window");
    }
    fn toggle_window_tab_overview(&self) {
        self.0.note("toggle_window_tab_overview");
    }
    fn set_tabbing_identifier(&self, _: Option<String>) {
        self.0.note("set_tabbing_identifier");
    }
    fn native_window_state(&self) -> Option<Vec<u8>> {
        Some(vec![7])
    }
    fn restore_native_window_state(&self, _: &[u8]) {
        self.0.note("restore_native_window_state");
    }
    #[cfg(target_os = "windows")]
    fn get_raw_handle(&self) -> windows::Win32::Foundation::HWND {
        windows::Win32::Foundation::HWND(std::ptr::dangling_mut())
    }
    fn inner_window_bounds(&self) -> WindowBounds {
        WindowBounds::Maximized(viewport())
    }
    fn request_decorations(&self, _: WindowDecorations) {
        self.0.note("request_decorations");
    }
    fn show_window_menu(&self, position: Point<Pixels>) {
        *self.0.last_point.borrow_mut() = Some(position);
    }
    fn start_window_move(&self) {
        self.0.note("start_window_move");
    }
    fn can_start_external_drag(&self) -> bool {
        true
    }
    fn start_external_drag(&self, _: &ExternalDragPayload) -> bool {
        true
    }
    fn start_window_resize(&self, _: ResizeEdge) {
        self.0.note("start_window_resize");
    }
    fn set_exclusive_zone(&self, zone: Pixels) {
        *self.0.last_px.borrow_mut() = Some(zone);
    }
    #[cfg(target_os = "linux")]
    fn set_exclusive_edge(&self, _: gpui::layer_shell::Anchor) {
        self.0.note("set_exclusive_edge");
    }
    fn set_input_region(&self, region: Option<&[Bounds<Pixels>]>) {
        *self.0.last_region.borrow_mut() = region.map(<[_]>::to_vec);
    }
    fn window_decorations(&self) -> Decorations {
        decorations()
    }
    fn set_app_id(&mut self, _: &str) {
        self.0.note("set_app_id");
    }
    fn map_window(&mut self) -> anyhow::Result<()> {
        anyhow::bail!("fake map_window")
    }
    fn window_controls(&self) -> WindowControls {
        controls()
    }
    fn set_client_inset(&self, inset: Pixels) {
        *self.0.last_px.borrow_mut() = Some(inset);
    }
    fn set_client_corner_radii(&self, radii: Corners<Pixels>) {
        *self.0.last_corners.borrow_mut() = Some(radii);
    }
    fn gpu_specs(&self) -> Option<GpuSpecs> {
        None
    }
    fn update_ime_position(&self, bounds: Bounds<Pixels>) {
        *self.0.ime.borrow_mut() = Some(bounds);
    }
    fn insets(&self) -> WindowInsets {
        insets()
    }
    fn on_insets_changed(&self, callback: Box<dyn FnMut(WindowInsets)>) {
        *self.0.on_insets.borrow_mut() = Some(callback);
    }
    fn set_back_handler(&self, _: Box<dyn FnMut()>) {
        self.0.note("set_back_handler");
    }
    fn set_back_enabled(&self, _: bool) {
        self.0.note("set_back_enabled");
    }
    fn show_soft_keyboard(&self) {
        self.0.note("show_soft_keyboard");
    }
    fn hide_soft_keyboard(&self) {
        self.0.note("hide_soft_keyboard");
    }
    fn text_input_state_changed(&self, _: gpui::TextInputStateChange) {
        self.0.note("text_input_state_changed");
    }
    fn play_system_bell(&self) {
        self.0.note("play_system_bell");
    }
    fn a11y_init(&self, _: A11yCallbacks) {
        self.0.note("a11y_init");
    }
    fn a11y_tree_update(&self, _: accesskit::TreeUpdate) {
        self.0.note("a11y_tree_update");
    }
    fn a11y_update_window_bounds(&self) {
        self.0.note("a11y_update_window_bounds");
    }
}

/// A platform whose `open_window` records the parameters and returns a [`FakeWindow`].
#[derive(Default)]
pub struct FakePlatform {
    pub log: Log,
    pub window: RefCell<Option<Rc<Shared>>>,
}

impl FakePlatform {
    fn note(&self, what: &str) {
        self.log.borrow_mut().push(what.to_string());
    }
    pub fn saw(&self, what: &str) -> bool {
        self.log.borrow().iter().any(|l| l == what)
    }
}

impl Platform for FakePlatform {
    fn platform_info(&self) -> PlatformInfo {
        unimplemented!()
    }
    fn background_executor(&self) -> BackgroundExecutor {
        unimplemented!()
    }
    fn foreground_executor(&self) -> ForegroundExecutor {
        unimplemented!()
    }
    fn text_system(&self) -> Arc<dyn PlatformTextSystem> {
        unimplemented!()
    }
    fn run(&self, _: Box<dyn 'static + FnOnce()>) {
        unimplemented!()
    }
    fn quit(&self) {
        self.note("quit");
    }
    fn set_initial_windowing(&self, _: gpui::WindowingRequest) {
        self.note("set_initial_windowing");
    }
    fn restart(&self, _: Option<PathBuf>, _: Vec<std::ffi::OsString>) {}
    fn activate(&self, _: bool) {}
    fn set_activation_policy(&self, _: ActivationPolicy) {
        self.note("set_activation_policy");
    }
    fn hide(&self) {}
    fn hide_other_apps(&self) {}
    fn unhide_other_apps(&self) {}
    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        Vec::new()
    }
    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }
    fn on_displays_changed(&self, _: Box<dyn FnMut()>) {}
    fn active_window(&self) -> Option<AnyWindowHandle> {
        None
    }
    fn window_stack(&self) -> Option<Vec<AnyWindowHandle>> {
        Some(Vec::new())
    }
    fn is_screen_capture_supported(&self) -> bool {
        true
    }
    fn open_window(
        &self,
        _: AnyWindowHandle,
        options: WindowParams,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        let _ = options;
        let shared = Rc::new(Shared::default());
        *self.window.borrow_mut() = Some(shared.clone());
        Ok(Box::new(FakeWindow(shared)))
    }
    fn window_appearance(&self) -> WindowAppearance {
        WindowAppearance::Light
    }
    fn set_window_appearance(&self, _: Option<WindowAppearance>) {
        self.note("set_window_appearance");
    }
    fn text_scale_factor(&self) -> f32 {
        1.5
    }
    fn on_text_scale_factor_change(&self, _: Box<dyn FnMut()>) {
        self.note("on_text_scale_factor_change");
    }
    fn open_url(&self, _: &str) {}
    fn on_open_urls(&self, _: Box<dyn FnMut(Vec<String>)>) {}
    fn register_url_scheme(&self, _: &str) -> Task<anyhow::Result<()>> {
        unimplemented!()
    }
    fn prompt_for_paths(
        &self,
        _: PathPromptOptions,
    ) -> oneshot::Receiver<anyhow::Result<Option<Vec<PathBuf>>>> {
        unimplemented!()
    }
    fn prompt_for_new_path(
        &self,
        _: &Path,
        _: Option<&str>,
    ) -> oneshot::Receiver<anyhow::Result<Option<PathBuf>>> {
        unimplemented!()
    }
    fn can_select_mixed_files_and_dirs(&self) -> bool {
        true
    }
    fn reveal_path(&self, _: &Path) {}
    fn open_with_system(&self, _: &Path) {}
    fn on_quit(&self, _: Box<dyn FnMut() -> bool>) {}
    fn on_reopen(&self, _: Box<dyn FnMut()>) {}
    fn on_system_sleep(&self, _: Box<dyn FnMut()>) {}
    fn on_system_wake(&self, _: Box<dyn FnMut()>) {}
    fn on_app_lifecycle(&self, _: Box<dyn FnMut(gpui::AppLifecyclePhase)>) {
        self.note("on_app_lifecycle");
    }
    fn on_memory_warning(&self, _: Box<dyn FnMut()>) {
        self.note("on_memory_warning");
    }
    fn set_menus(&self, _: Vec<Menu>, _: &Keymap) {}
    fn set_dock_menu(&self, _: Vec<MenuItem>, _: &Keymap) {}
    fn perform_dock_menu_action(&self, _: usize) {
        self.note("perform_dock_menu_action");
    }
    fn add_recent_document(&self, _: &Path) {
        self.note("add_recent_document");
    }
    fn on_app_menu_action(&self, _: Box<dyn FnMut(&dyn Action)>) {}
    fn on_will_open_app_menu(&self, _: Box<dyn FnMut()>) {}
    fn on_validate_app_menu_command(&self, _: Box<dyn FnMut(&dyn Action) -> bool>) {}
    fn debug_state(&self) -> serde_json::Value {
        serde_json::json!("fake platform")
    }
    fn thermal_state(&self) -> ThermalState {
        unimplemented!()
    }
    fn on_thermal_state_change(&self, _: Box<dyn FnMut()>) {}
    fn prevent_idle_sleep(&self, _: &str) -> Task<anyhow::Result<ActivityGuard>> {
        unimplemented!()
    }
    fn on_power_mode_change(&self, _: Box<dyn FnMut()>) {
        self.note("on_power_mode_change");
    }
    fn set_app_identity(&self, _: &str, _: &str) {
        self.note("set_app_identity");
    }
    fn compositor_name(&self) -> &'static str {
        "fake-compositor"
    }
    fn app_path(&self) -> anyhow::Result<PathBuf> {
        unimplemented!()
    }
    fn path_for_auxiliary_executable(&self, _: &str) -> anyhow::Result<PathBuf> {
        unimplemented!()
    }
    fn set_cursor_style(&self, _: CursorStyle) {}
    fn hide_cursor_until_mouse_moves(&self) {}
    fn is_cursor_visible(&self) -> bool {
        true
    }
    fn should_auto_hide_scrollbars(&self) -> bool {
        true
    }
    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        None
    }
    fn read_from_clipboard_async(
        &self,
    ) -> Task<Result<Option<ClipboardItem>, gpui::ClipboardReadError>> {
        Task::ready(Ok(Some(ClipboardItem::new_string("async".into()))))
    }
    fn write_to_clipboard(&self, _: ClipboardItem) {}
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn read_from_primary(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn write_to_primary(&self, _: ClipboardItem) {}
    #[cfg(target_os = "macos")]
    fn read_from_find_pasteboard(&self) -> Option<ClipboardItem> {
        None
    }
    #[cfg(target_os = "macos")]
    fn write_to_find_pasteboard(&self, _: ClipboardItem) {}
    fn write_credentials(&self, _: &str, _: &str, _: &[u8]) -> Task<anyhow::Result<()>> {
        unimplemented!()
    }
    #[cfg(target_os = "macos")]
    fn write_credentials_if_not_exists(
        &self,
        _: &str,
        _: &str,
        _: &[u8],
    ) -> Task<anyhow::Result<bool>> {
        Task::ready(Ok(true))
    }
    fn read_credentials(&self, _: &str) -> Task<anyhow::Result<Option<(String, Vec<u8>)>>> {
        unimplemented!()
    }
    fn delete_credentials(&self, _: &str) -> Task<anyhow::Result<()>> {
        unimplemented!()
    }
    fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout> {
        unimplemented!()
    }
    fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper> {
        unimplemented!()
    }
    fn on_keyboard_layout_change(&self, _: Box<dyn FnMut()>) {}
}
