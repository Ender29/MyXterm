//! [`ScaledWindow`]: a platform window as GPUI sees it at user factor `U`.

use crate::input::input_to_layout;
use crate::{
    Factor, bounds_to_layout, bounds_to_os, corners_to_os, edges_to_layout, point_to_layout,
    point_to_os, size_to_layout, size_to_os, to_os,
};
use futures::channel::oneshot;
use gpui::{
    A11yCallbacks, Bounds, Capslock, Corners, Decorations, DispatchEventResult,
    ExternalDragPayload, GpuSpecs, KeyDownEvent, Modifiers, NativeViewId, Pixels, PlatformAtlas,
    PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point, PromptButton,
    PromptLevel, RequestFrameOptions, ResizeEdge, Scene, Size, SystemWindowTab,
    TextInputConfiguration, TextInputStateChange, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowControls, WindowDecorations, WindowInsets,
    WindowVisibility,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::rc::Rc;
use std::sync::Arc;

/// Wraps the platform's window. Reports `scale_factor = S × U` and `content_size / U`; converts every point and size
/// that crosses the boundary (design §4.2). `bounds`, `window_bounds`, `inner_window_bounds` and the displays stay in
/// OS px, so a saved geometry is valid at any `U`. `update_ime_position` and the traffic-light position are passed
/// through: their values are already OS px ([`crate::ScaledInputHandler`]; the app computes the traffic lights).
pub struct ScaledWindow {
    inner: Box<dyn PlatformWindow>,
    factor: Factor,
}

impl ScaledWindow {
    pub fn new(inner: Box<dyn PlatformWindow>, factor: Factor) -> Self {
        Self { inner, factor }
    }

    fn u(&self) -> f32 {
        self.factor.get()
    }
}

impl HasWindowHandle for ScaledWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.inner.window_handle()
    }
}

impl HasDisplayHandle for ScaledWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.inner.display_handle()
    }
}

#[deny(clippy::missing_trait_methods)]
// `as_test` (test-support only) returns a type GPUI keeps crate-private, so no wrapper outside GPUI can forward it;
// the decorator is never used under GPUI's test platform. With test-support off (the app's own build, and CI's
// `cargo clippy -p myxterm-ui-scale`) the lint covers every method.
#[cfg_attr(feature = "test-support", allow(clippy::missing_trait_methods))]
impl PlatformWindow for ScaledWindow {
    fn bounds(&self) -> Bounds<Pixels> {
        self.inner.bounds()
    }

    fn is_maximized(&self) -> bool {
        self.inner.is_maximized()
    }

    fn window_bounds(&self) -> WindowBounds {
        self.inner.window_bounds()
    }

    fn content_size(&self) -> Size<Pixels> {
        size_to_layout(self.inner.content_size(), self.u())
    }

    fn visual_viewport_bounds(&self) -> Bounds<Pixels> {
        bounds_to_layout(self.inner.visual_viewport_bounds(), self.u())
    }

    fn on_visual_viewport_changed(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_visual_viewport_changed(callback);
    }

    fn prepare_frame(&self) -> bool {
        self.inner.prepare_frame()
    }

    fn resize(&mut self, size: Size<Pixels>) {
        let u = self.u();
        self.inner.resize(size_to_os(size, u));
    }

    fn scale_factor(&self) -> f32 {
        let s = self.inner.scale_factor();
        let u = self.u();
        if u == 1.0 { s } else { s * u }
    }

    fn appearance(&self) -> WindowAppearance {
        self.inner.appearance()
    }

    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        self.inner.display()
    }

    fn mouse_position(&self) -> Point<Pixels> {
        point_to_layout(self.inner.mouse_position(), self.u())
    }

    fn modifiers(&self) -> Modifiers {
        self.inner.modifiers()
    }

    fn capslock(&self) -> Capslock {
        self.inner.capslock()
    }

    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        self.inner.set_input_handler(input_handler);
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.inner.take_input_handler()
    }

    fn set_text_input_configuration(&mut self, configuration: TextInputConfiguration) {
        self.inner.set_text_input_configuration(configuration);
    }

    fn prompt(
        &self,
        level: PromptLevel,
        msg: &str,
        detail: Option<&str>,
        answers: &[PromptButton],
    ) -> Option<oneshot::Receiver<usize>> {
        self.inner.prompt(level, msg, detail, answers)
    }

    fn activate(&self) {
        self.inner.activate();
    }

    fn request_attention(&self) {
        self.inner.request_attention();
    }

    fn is_active(&self) -> bool {
        self.inner.is_active()
    }

    fn visibility(&self) -> WindowVisibility {
        self.inner.visibility()
    }

    fn is_hovered(&self) -> bool {
        self.inner.is_hovered()
    }

    fn background_appearance(&self) -> WindowBackgroundAppearance {
        self.inner.background_appearance()
    }

    fn set_title(&mut self, title: &str) {
        self.inner.set_title(title);
    }

    fn set_background_appearance(&self, background_appearance: WindowBackgroundAppearance) {
        self.inner.set_background_appearance(background_appearance);
    }

    fn minimize(&self) {
        self.inner.minimize();
    }

    fn zoom(&self) {
        self.inner.zoom();
    }

    fn toggle_fullscreen(&self) {
        self.inner.toggle_fullscreen();
    }

    fn is_fullscreen(&self) -> bool {
        self.inner.is_fullscreen()
    }

    fn debug_state(&self) -> serde_json::Value {
        self.inner.debug_state()
    }

    fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        self.inner.frame_waker()
    }

    fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>) {
        self.inner.on_request_frame(callback);
    }

    /// The one hot path: a multiply per coordinate, no allocation (the closure is boxed once, here).
    fn on_input(&self, mut callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>) {
        let factor = self.factor.clone();
        self.inner.on_input(Box::new(move |input| {
            callback(input_to_layout(input, factor.get()))
        }));
    }

    fn on_active_status_change(&self, callback: Box<dyn FnMut(bool)>) {
        self.inner.on_active_status_change(callback);
    }

    fn on_visibility_change(&self, callback: Box<dyn FnMut(WindowVisibility)>) {
        self.inner.on_visibility_change(callback);
    }

    fn on_hover_status_change(&self, callback: Box<dyn FnMut(bool)>) {
        self.inner.on_hover_status_change(callback);
    }

    /// GPUI ignores the arguments and re-reads the window; converted anyway, so they agree with the getters.
    fn on_resize(&self, mut callback: Box<dyn FnMut(Size<Pixels>, f32)>) {
        let factor = self.factor.clone();
        self.inner.on_resize(Box::new(move |size, scale| {
            let u = factor.get();
            let scale = if u == 1.0 { scale } else { scale * u };
            callback(size_to_layout(size, u), scale)
        }));
    }

    fn on_moved(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_moved(callback);
    }

    fn on_display_changed(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_display_changed(callback);
    }

    fn on_should_close(&self, callback: Box<dyn FnMut() -> bool>) {
        self.inner.on_should_close(callback);
    }

    fn on_hit_test_window_control(&self, callback: Box<dyn FnMut() -> Option<WindowControlArea>>) {
        self.inner.on_hit_test_window_control(callback);
    }

    fn on_close(&self, callback: Box<dyn FnOnce()>) {
        self.inner.on_close(callback);
    }

    // The one `unsafe` of this crate: forwarding an `unsafe fn` needs an `unsafe` block. The caller's contract (a
    // live view, not in another hierarchy) is passed on unchanged. MyXterm embeds no native views.
    #[allow(unsafe_code)]
    unsafe fn attach_native_view(
        &self,
        id: NativeViewId,
        view: std::ptr::NonNull<std::ffi::c_void>,
    ) -> Option<Box<dyn std::any::Any>> {
        // SAFETY: the same contract as this method's, which the caller upholds.
        unsafe { self.inner.attach_native_view(id, view) }
    }

    fn set_focused_native_view(&self, id: Option<NativeViewId>) {
        self.inner.set_focused_native_view(id);
    }

    fn on_hit_test_native_view(
        &self,
        mut callback: Box<dyn FnMut(Point<Pixels>) -> Option<NativeViewId>>,
    ) {
        let factor = self.factor.clone();
        self.inner.on_hit_test_native_view(Box::new(move |p| {
            callback(point_to_layout(p, factor.get()))
        }));
    }

    fn on_native_view_focused(&self, callback: Box<dyn FnMut(NativeViewId)>) {
        self.inner.on_native_view_focused(callback);
    }

    fn on_key_down_before_native_view(&self, callback: Box<dyn FnMut(KeyDownEvent) -> bool>) {
        self.inner.on_key_down_before_native_view(callback);
    }

    fn on_appearance_changed(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_appearance_changed(callback);
    }

    fn on_button_layout_changed(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_button_layout_changed(callback);
    }

    fn draw(&self, scene: &Scene) {
        self.inner.draw(scene);
    }

    fn schedule_frame(&self) {
        self.inner.schedule_frame();
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.inner.sprite_atlas()
    }

    fn is_subpixel_rendering_supported(&self) -> bool {
        self.inner.is_subpixel_rendering_supported()
    }

    fn get_title(&self) -> String {
        self.inner.get_title()
    }

    fn tabbed_windows(&self) -> Option<Vec<SystemWindowTab>> {
        self.inner.tabbed_windows()
    }

    fn tab_bar_visible(&self) -> bool {
        self.inner.tab_bar_visible()
    }

    fn set_edited(&mut self, edited: bool) {
        self.inner.set_edited(edited);
    }

    fn set_document_path(&self, path: Option<&std::path::Path>) {
        self.inner.set_document_path(path);
    }

    fn toggle_simple_fullscreen(&self) {
        self.inner.toggle_simple_fullscreen();
    }

    fn is_simple_fullscreen(&self) -> bool {
        self.inner.is_simple_fullscreen()
    }

    /// Passed through (design review M2): the app gives OS px computed for the current `U`.
    #[cfg(target_os = "macos")]
    fn set_traffic_light_position(&self, position: Point<Pixels>) {
        self.inner.set_traffic_light_position(position);
    }

    #[cfg(target_os = "macos")]
    fn set_native_titlebar_visibility(&self, visible: bool) {
        self.inner.set_native_titlebar_visibility(visible);
    }

    fn show_character_palette(&self) {
        self.inner.show_character_palette();
    }

    fn titlebar_double_click(&self, is_resizable: bool, is_minimizable: bool) {
        self.inner
            .titlebar_double_click(is_resizable, is_minimizable);
    }

    fn on_move_tab_to_new_window(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_move_tab_to_new_window(callback);
    }

    fn on_merge_all_windows(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_merge_all_windows(callback);
    }

    fn on_select_previous_tab(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_select_previous_tab(callback);
    }

    fn on_select_next_tab(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_select_next_tab(callback);
    }

    fn on_toggle_tab_bar(&self, callback: Box<dyn FnMut()>) {
        self.inner.on_toggle_tab_bar(callback);
    }

    fn merge_all_windows(&self) {
        self.inner.merge_all_windows();
    }

    fn move_tab_to_new_window(&self) {
        self.inner.move_tab_to_new_window();
    }

    fn toggle_window_tab_overview(&self) {
        self.inner.toggle_window_tab_overview();
    }

    fn set_tabbing_identifier(&self, identifier: Option<String>) {
        self.inner.set_tabbing_identifier(identifier);
    }

    fn native_window_state(&self) -> Option<Vec<u8>> {
        self.inner.native_window_state()
    }

    fn restore_native_window_state(&self, state: &[u8]) {
        self.inner.restore_native_window_state(state);
    }

    #[cfg(target_os = "windows")]
    fn get_raw_handle(&self) -> windows::Win32::Foundation::HWND {
        self.inner.get_raw_handle()
    }

    fn inner_window_bounds(&self) -> WindowBounds {
        self.inner.inner_window_bounds()
    }

    fn request_decorations(&self, decorations: WindowDecorations) {
        self.inner.request_decorations(decorations);
    }

    fn show_window_menu(&self, position: Point<Pixels>) {
        self.inner.show_window_menu(point_to_os(position, self.u()));
    }

    fn start_window_move(&self) {
        self.inner.start_window_move();
    }

    fn can_start_external_drag(&self) -> bool {
        self.inner.can_start_external_drag()
    }

    fn start_external_drag(&self, payload: &ExternalDragPayload) -> bool {
        self.inner.start_external_drag(payload)
    }

    fn start_window_resize(&self, edge: ResizeEdge) {
        self.inner.start_window_resize(edge);
    }

    fn set_exclusive_zone(&self, zone: Pixels) {
        self.inner.set_exclusive_zone(to_os(zone, self.u()));
    }

    // gpui's `wayland` feature is always on here (crates/ui-scale/Cargo.toml).
    #[cfg(target_os = "linux")]
    fn set_exclusive_edge(&self, edge: gpui::layer_shell::Anchor) {
        self.inner.set_exclusive_edge(edge);
    }

    /// Allocates (only when called; MyXterm never calls it).
    fn set_input_region(&self, region: Option<&[Bounds<Pixels>]>) {
        let u = self.u();
        match region {
            Some(r) if u != 1.0 => {
                let os: Vec<Bounds<Pixels>> = r.iter().map(|b| bounds_to_os(*b, u)).collect();
                self.inner.set_input_region(Some(&os));
            }
            other => self.inner.set_input_region(other),
        }
    }

    fn window_decorations(&self) -> Decorations {
        self.inner.window_decorations()
    }

    fn set_app_id(&mut self, app_id: &str) {
        self.inner.set_app_id(app_id);
    }

    fn map_window(&mut self) -> anyhow::Result<()> {
        self.inner.map_window()
    }

    fn window_controls(&self) -> WindowControls {
        self.inner.window_controls()
    }

    fn set_client_inset(&self, inset: Pixels) {
        self.inner.set_client_inset(to_os(inset, self.u()));
    }

    fn set_client_corner_radii(&self, radii: Corners<Pixels>) {
        self.inner
            .set_client_corner_radii(corners_to_os(radii, self.u()));
    }

    fn gpu_specs(&self) -> Option<GpuSpecs> {
        self.inner.gpu_specs()
    }

    /// Passed through: the bounds come from [`crate::ScaledInputHandler`], already in OS px (design §4.3).
    fn update_ime_position(&self, bounds: Bounds<Pixels>) {
        self.inner.update_ime_position(bounds);
    }

    fn insets(&self) -> WindowInsets {
        insets_to_layout(self.inner.insets(), self.u())
    }

    fn on_insets_changed(&self, mut callback: Box<dyn FnMut(WindowInsets)>) {
        let factor = self.factor.clone();
        self.inner.on_insets_changed(Box::new(move |i| {
            callback(insets_to_layout(i, factor.get()))
        }));
    }

    fn set_back_handler(&self, callback: Box<dyn FnMut()>) {
        self.inner.set_back_handler(callback);
    }

    fn set_back_enabled(&self, enabled: bool) {
        self.inner.set_back_enabled(enabled);
    }

    fn show_soft_keyboard(&self) {
        self.inner.show_soft_keyboard();
    }

    fn hide_soft_keyboard(&self) {
        self.inner.hide_soft_keyboard();
    }

    fn text_input_state_changed(&self, change: TextInputStateChange) {
        self.inner.text_input_state_changed(change);
    }

    fn play_system_bell(&self) {
        self.inner.play_system_bell();
    }

    fn a11y_init(&self, callbacks: A11yCallbacks) {
        self.inner.a11y_init(callbacks);
    }

    /// Node bounds are computed by GPUI from `Window::scale_factor()`, which is the true device scale here.
    fn a11y_tree_update(&self, tree_update: accesskit::TreeUpdate) {
        self.inner.a11y_tree_update(tree_update);
    }

    fn a11y_update_window_bounds(&self) {
        self.inner.a11y_update_window_bounds();
    }

    #[cfg(feature = "test-support")]
    fn render_to_image(&self, scene: &Scene) -> anyhow::Result<image::RgbaImage> {
        self.inner.render_to_image(scene)
    }
}

fn insets_to_layout(i: WindowInsets, u: f32) -> WindowInsets {
    WindowInsets {
        safe_area: edges_to_layout(i.safe_area, u),
        ime: edges_to_layout(i.ime, u),
        corner_radii: crate::corners_to_layout(i.corner_radii, u),
    }
}
