mod chrome;
mod pages;
mod state;

use state::{
    AccentPreset, ShowcaseApp, ShowcasePage, ACT_ACCENT_AMBER, ACT_ACCENT_EMERALD,
    ACT_ACCENT_INDIGO, ACT_ACCENT_ROSE, ACT_ACCENT_SKY, ACT_BTN_CANCEL, ACT_BTN_DEPLOY,
    ACT_BTN_EXPORT, ACT_BTN_GRADIENT, ACT_BTN_INSPECT, ACT_BTN_RESET, ACT_CHECK_A11Y,
    ACT_CHECK_GPU, ACT_CLOSE_MENU, ACT_CLOSE_MODAL, ACT_CONFIRM_MODAL, ACT_DENSITY_COMFORTABLE,
    ACT_DENSITY_COMPACT, ACT_DENSITY_STANDARD, ACT_DISMISS_TOAST, ACT_DONUT_CLICK, ACT_EMPTY_CTA,
    ACT_GRID_CLEAR, ACT_GRID_PAGE_DN, ACT_GRID_PAGE_UP, ACT_GRID_ROW_BASE, ACT_GRID_SCROLL_TRACK,
    ACT_GRID_SEARCH, ACT_INPUT_PASS, ACT_INPUT_SEARCH, ACT_INPUT_STYLED, ACT_KNOB_0, ACT_KNOB_1,
    ACT_KNOB_2, ACT_KNOB_3, ACT_LIST_BASE, ACT_MENU_COPY, ACT_MENU_INSPECT, ACT_MENU_RESET,
    ACT_MENU_THEME, ACT_OPEN_MODAL, ACT_RADIO_0, ACT_RADIO_1, ACT_RADIO_2, ACT_RETRY_ERROR,
    ACT_SEG_0, ACT_SEG_1, ACT_SEG_2, ACT_SELECT_OPT_0, ACT_SELECT_OPT_1, ACT_SELECT_OPT_2,
    ACT_SELECT_TOGGLE, ACT_SLIDER_DEC, ACT_SLIDER_INC, ACT_SLIDER_TRACK, ACT_SORT_LATENCY,
    ACT_SORT_LOAD, ACT_SORT_SKU, ACT_SPLITTER_V, ACT_SWITCH_TELEMETRY, ACT_SWITCH_VSYNC,
    ACT_TEXTAREA_CODE, ACT_TOGGLE_GRID, ACT_TOGGLE_LIVE, ACT_TOGGLE_MENU, ACT_TOGGLE_THEME,
    ACT_TOGGLE_TOAST, ACT_TOGGLE_TOOLTIP, ACT_TREE_SELECT_BASE, ACT_TREE_TOGGLE_BASE,
    ACT_WIN_CLOSE, ACT_WIN_DRAG, ACT_WIN_MAX, ACT_WIN_MIN,
};
use zero_ui::{
    col, run_headless_smoke_test, run_with_options, scroll_offset_from_pointer,
    slider_value_from_pointer, splitter_size_from_pointer, AppEvent, Density, Element, KeyCode,
    RunOptions, StatusTone, UiContext, ZApplication, ZTheme,
};

impl ShowcaseApp {
    fn focus_single_input(&mut self, target: u64) {
        self.search_input.set_focused(target == ACT_INPUT_SEARCH);
        self.styled_input.set_focused(target == ACT_INPUT_STYLED);
        self.password_input.set_focused(target == ACT_INPUT_PASS);
        self.code_editor.set_focused(target == ACT_TEXTAREA_CODE);
        self.grid_search.set_focused(target == ACT_GRID_SEARCH);
    }

    fn route_pointer_to_inputs(&mut self, action: u64, event: &AppEvent, ctx: &UiContext) -> bool {
        if action == ACT_INPUT_SEARCH {
            self.focus_single_input(ACT_INPUT_SEARCH);
            self.search_input
                .handle_event_for_action(ACT_INPUT_SEARCH, event, ctx.modifiers);
            return true;
        }
        if action == ACT_INPUT_STYLED {
            self.focus_single_input(ACT_INPUT_STYLED);
            self.styled_input
                .handle_event_for_action(ACT_INPUT_STYLED, event, ctx.modifiers);
            return true;
        }
        if action == ACT_INPUT_PASS {
            self.focus_single_input(ACT_INPUT_PASS);
            self.password_input
                .handle_event_for_action(ACT_INPUT_PASS, event, ctx.modifiers);
            return true;
        }
        if action == ACT_TEXTAREA_CODE {
            self.focus_single_input(ACT_TEXTAREA_CODE);
            self.code_editor
                .handle_event_for_action(ACT_TEXTAREA_CODE, event, ctx.modifiers);
            return true;
        }
        if action == ACT_GRID_SEARCH {
            self.focus_single_input(ACT_GRID_SEARCH);
            if self
                .grid_search
                .handle_event_for_action(ACT_GRID_SEARCH, event, ctx.modifiers)
            {
                self.rebuild_grid_filter();
            }
            return true;
        }
        false
    }

    fn grid_visible_rows(&self, ctx: &UiContext) -> usize {
        let avail_h = (ctx.window_size.1 - 222.0).max(160.0);
        ((avail_h / 28.0).floor() as usize).clamp(6, 24)
    }
}

impl ZApplication for ShowcaseApp {
    fn on_init(&mut self, ctx: &mut UiContext) {
        self.apply_theme(ctx);
        // Trigger one delayed redraw so frame metrics (node_count, fps, frame_ms) populate on startup.
        ctx.request_redraw_after(std::time::Duration::from_millis(80));
    }

    fn update(&mut self, event: AppEvent, ctx: &mut UiContext) {
        match event {
            AppEvent::Click(id) => {
                if let Some(next_page) = chrome::page_from_action(id) {
                    self.page = next_page;
                    self.select_expanded = false;
                    self.context_menu = None;
                    self.status_msg = format!("Switched to {}", next_page.title());
                    return;
                }
                if id == ACT_WIN_MIN {
                    ctx.set_minimized();
                } else if id == ACT_WIN_MAX {
                    ctx.toggle_maximized();
                } else if id == ACT_WIN_CLOSE {
                    ctx.request_exit();
                } else if id == ACT_TOGGLE_THEME || id == ACT_MENU_THEME {
                    self.dark_mode = !self.dark_mode;
                    self.context_menu = None;
                    self.apply_theme(ctx);
                    self.status_msg = format!(
                        "Theme: {}",
                        if self.dark_mode {
                            "Obsidian Dark"
                        } else {
                            "Clean Light"
                        }
                    );
                } else if id == ACT_DENSITY_COMPACT {
                    self.density = Density::Compact;
                    self.apply_theme(ctx);
                    self.status_msg = "Density: Compact (24px)".to_string();
                } else if id == ACT_DENSITY_STANDARD {
                    self.density = Density::Standard;
                    self.apply_theme(ctx);
                    self.status_msg = "Density: Standard (28px)".to_string();
                } else if id == ACT_DENSITY_COMFORTABLE {
                    self.density = Density::Comfortable;
                    self.apply_theme(ctx);
                    self.status_msg = "Density: Comfortable (34px)".to_string();
                } else if id == ACT_ACCENT_SKY {
                    self.accent = AccentPreset::Sky;
                    self.apply_theme(ctx);
                } else if id == ACT_ACCENT_INDIGO {
                    self.accent = AccentPreset::Indigo;
                    self.apply_theme(ctx);
                } else if id == ACT_ACCENT_EMERALD {
                    self.accent = AccentPreset::Emerald;
                    self.apply_theme(ctx);
                } else if id == ACT_ACCENT_AMBER {
                    self.accent = AccentPreset::Amber;
                    self.apply_theme(ctx);
                } else if id == ACT_ACCENT_ROSE {
                    self.accent = AccentPreset::Rose;
                    self.apply_theme(ctx);
                } else if id == ACT_BTN_DEPLOY || id == ACT_BTN_GRADIENT {
                    self.show_toast = true;
                    self.toast_tone = StatusTone::Success;
                    self.status_msg = "Deployed release pipeline snapshot".to_string();
                } else if id == ACT_BTN_EXPORT {
                    self.status_msg = "Exported telemetry draw-list metrics".to_string();
                } else if id == ACT_BTN_INSPECT {
                    ctx.inspector_enabled = !ctx.inspector_enabled;
                    self.status_msg = format!("Layout Inspector: {}", ctx.inspector_enabled);
                } else if id == ACT_BTN_RESET {
                    self.slider_val = 76.0;
                    self.knobs = [0.72, 0.45, 0.86, 0.58];
                    self.status_msg = "Controls reset to defaults".to_string();
                } else if id == ACT_BTN_CANCEL {
                    self.status_msg = "Action cancelled".to_string();
                } else if id == ACT_TOGGLE_LIVE {
                    self.toggle_live = !self.toggle_live;
                } else if id == ACT_TOGGLE_GRID {
                    self.toggle_grid = !self.toggle_grid;
                } else if id == ACT_SEG_0 {
                    self.segment_idx = 0;
                } else if id == ACT_SEG_1 {
                    self.segment_idx = 1;
                } else if id == ACT_SEG_2 {
                    self.segment_idx = 2;
                } else if id == ACT_CHECK_GPU {
                    self.checkbox_gpu = !self.checkbox_gpu;
                } else if id == ACT_CHECK_A11Y {
                    self.checkbox_a11y = !self.checkbox_a11y;
                } else if id == ACT_SWITCH_VSYNC {
                    self.switch_vsync = !self.switch_vsync;
                } else if id == ACT_SWITCH_TELEMETRY {
                    self.switch_telemetry = !self.switch_telemetry;
                } else if id == ACT_RADIO_0 {
                    self.radio_idx = 0;
                } else if id == ACT_RADIO_1 {
                    self.radio_idx = 1;
                } else if id == ACT_RADIO_2 {
                    self.radio_idx = 2;
                } else if id == ACT_SLIDER_DEC {
                    self.slider_val = (self.slider_val - 6.0).clamp(0.0, 100.0);
                } else if id == ACT_SLIDER_INC {
                    self.slider_val = (self.slider_val + 6.0).clamp(0.0, 100.0);
                } else if id == ACT_SELECT_TOGGLE {
                    self.select_expanded = !self.select_expanded;
                } else if id == ACT_SELECT_OPT_0 {
                    self.region_idx = 0;
                    self.select_expanded = false;
                } else if id == ACT_SELECT_OPT_1 {
                    self.region_idx = 1;
                    self.select_expanded = false;
                } else if id == ACT_SELECT_OPT_2 {
                    self.region_idx = 2;
                    self.select_expanded = false;
                } else if id == ACT_DONUT_CLICK {
                    self.donut_highlight = (self.donut_highlight + 1) % 4;
                } else if id == ACT_GRID_CLEAR {
                    self.grid_search.clear();
                    self.rebuild_grid_filter();
                } else if id == ACT_GRID_PAGE_UP {
                    let vis = self.grid_visible_rows(ctx);
                    self.scroll_row = self.scroll_row.saturating_sub(vis);
                } else if id == ACT_GRID_PAGE_DN {
                    let vis = self.grid_visible_rows(ctx);
                    let max_s = self.filtered_indices.len().saturating_sub(vis);
                    self.scroll_row = (self.scroll_row + vis).min(max_s);
                } else if id == ACT_SORT_SKU {
                    self.toggle_sort(0);
                } else if id == ACT_SORT_LOAD {
                    self.toggle_sort(3);
                } else if id == ACT_SORT_LATENCY {
                    self.toggle_sort(4);
                } else if id == ACT_OPEN_MODAL {
                    self.show_modal = true;
                    self.context_menu = None;
                } else if id == ACT_CLOSE_MODAL {
                    self.show_modal = false;
                } else if id == ACT_CONFIRM_MODAL {
                    self.show_modal = false;
                    self.show_toast = true;
                    self.toast_tone = StatusTone::Success;
                    self.status_msg = "Modal snapshot applied".to_string();
                } else if id == ACT_TOGGLE_MENU {
                    self.context_menu = if self.context_menu.is_some() {
                        None
                    } else {
                        Some((480.0, 210.0))
                    };
                } else if id == ACT_CLOSE_MENU {
                    self.context_menu = None;
                } else if id == ACT_MENU_COPY {
                    self.context_menu = None;
                    self.show_toast = true;
                    self.status_msg = "Copied telemetry snapshot to clipboard".to_string();
                } else if id == ACT_MENU_INSPECT {
                    self.context_menu = None;
                    ctx.inspector_enabled = !ctx.inspector_enabled;
                } else if id == ACT_MENU_RESET {
                    self.context_menu = None;
                    self.show_modal = false;
                    self.show_toast = false;
                    self.show_tooltip = false;
                } else if id == ACT_TOGGLE_TOAST {
                    self.show_toast = !self.show_toast;
                } else if id == ACT_DISMISS_TOAST {
                    self.show_toast = false;
                } else if id == ACT_TOGGLE_TOOLTIP {
                    self.show_tooltip = !self.show_tooltip;
                } else if id == ACT_RETRY_ERROR {
                    self.show_toast = true;
                    self.toast_tone = StatusTone::Info;
                    self.status_msg = "Retrying gateway handshake...".to_string();
                } else if id == ACT_EMPTY_CTA {
                    self.page = ShowcasePage::Data;
                } else if (ACT_TREE_TOGGLE_BASE..ACT_TREE_TOGGLE_BASE + 3).contains(&id) {
                    let idx = (id - ACT_TREE_TOGGLE_BASE) as usize;
                    self.tree_expanded[idx] = !self.tree_expanded[idx];
                } else if (ACT_TREE_SELECT_BASE..ACT_TREE_SELECT_BASE + 20).contains(&id) {
                    self.tree_selected = (id - ACT_TREE_SELECT_BASE) as usize;
                } else if (ACT_LIST_BASE..ACT_LIST_BASE + 10).contains(&id) {
                    self.list_selected = (id - ACT_LIST_BASE) as usize;
                } else if id >= ACT_GRID_ROW_BASE {
                    self.selected_row = (id - ACT_GRID_ROW_BASE) as usize;
                    if let Some(&orig) = self.filtered_indices.get(self.selected_row) {
                        self.status_msg = format!(
                            "Selected {} — {}",
                            self.grid_rows[orig].sku, self.grid_rows[orig].name
                        );
                    }
                }
            }
            AppEvent::PointerDown {
                action, x, y, rect, ..
            } => {
                if action == ACT_WIN_DRAG {
                    ctx.start_window_drag();
                } else if action == ACT_SLIDER_TRACK {
                    self.slider_val = slider_value_from_pointer(x, rect, 0.0, 100.0);
                } else if action == ACT_GRID_SCROLL_TRACK {
                    let vis = self.grid_visible_rows(ctx);
                    let row_h = 28.0;
                    let off = scroll_offset_from_pointer(
                        y,
                        rect,
                        vis as f32 * row_h,
                        self.filtered_indices.len() as f32 * row_h,
                    );
                    self.scroll_row = (off / row_h).round() as usize;
                } else if !self.route_pointer_to_inputs(action, &event, ctx) {
                    self.clear_text_focus();
                }
            }
            AppEvent::PointerDrag {
                action,
                x,
                y,
                dx,
                dy,
                rect,
            } => {
                if action == ACT_SLIDER_TRACK {
                    self.slider_val = slider_value_from_pointer(x, rect, 0.0, 100.0);
                } else if action == ACT_SPLITTER_V {
                    self.splitter_w = splitter_size_from_pointer(x, 12.0, 190.0, 420.0);
                } else if action == ACT_GRID_SCROLL_TRACK {
                    let vis = self.grid_visible_rows(ctx);
                    let row_h = 28.0;
                    let off = scroll_offset_from_pointer(
                        y,
                        rect,
                        vis as f32 * row_h,
                        self.filtered_indices.len() as f32 * row_h,
                    );
                    self.scroll_row = (off / row_h).round() as usize;
                } else if action == ACT_KNOB_0 {
                    self.knobs[0] = (self.knobs[0] + (dx - dy) * 0.005).clamp(0.0, 1.0);
                } else if action == ACT_KNOB_1 {
                    self.knobs[1] = (self.knobs[1] + (dx - dy) * 0.005).clamp(0.0, 1.0);
                } else if action == ACT_KNOB_2 {
                    self.knobs[2] = (self.knobs[2] + (dx - dy) * 0.005).clamp(0.0, 1.0);
                } else if action == ACT_KNOB_3 {
                    self.knobs[3] = (self.knobs[3] + (dx - dy) * 0.005).clamp(0.0, 1.0);
                } else {
                    let _ = self.route_pointer_to_inputs(action, &event, ctx);
                }
            }
            AppEvent::DoubleClick {
                action: Some(action),
                ..
            } => {
                let _ = self.route_pointer_to_inputs(action, &event, ctx);
            }
            AppEvent::RightClick { x, y, .. } => {
                self.context_menu = Some((x, y));
            }
            AppEvent::MouseWheel { delta_y, .. } => {
                if self.code_editor.focused {
                    self.code_editor.handle_event(&event, ctx.modifiers);
                } else if self.page == ShowcasePage::Data {
                    let vis = self.grid_visible_rows(ctx);
                    let max_s = self.filtered_indices.len().saturating_sub(vis);
                    if delta_y < 0.0 {
                        self.scroll_row = (self.scroll_row + 5).min(max_s);
                    } else if delta_y > 0.0 {
                        self.scroll_row = self.scroll_row.saturating_sub(5);
                    }
                }
            }
            AppEvent::KeyPress(_)
            | AppEvent::TextInput(_)
            | AppEvent::ImePreedit { .. }
            | AppEvent::ImeCommit(_) => {
                if self.any_input_focused() {
                    if self.search_input.focused {
                        self.search_input.handle_event(&event, ctx.modifiers);
                    } else if self.styled_input.focused {
                        self.styled_input.handle_event(&event, ctx.modifiers);
                    } else if self.password_input.focused {
                        self.password_input.handle_event(&event, ctx.modifiers);
                    } else if self.code_editor.focused {
                        self.code_editor.handle_event(&event, ctx.modifiers);
                    } else if self.grid_search.focused
                        && self.grid_search.handle_event(&event, ctx.modifiers)
                    {
                        self.rebuild_grid_filter();
                    }
                } else if let AppEvent::KeyPress(code) = event {
                    match code {
                        KeyCode::Digit1 => self.page = ShowcasePage::Hero,
                        KeyCode::Digit2 => self.page = ShowcasePage::Inputs,
                        KeyCode::Digit3 => self.page = ShowcasePage::Charts,
                        KeyCode::Digit4 => self.page = ShowcasePage::Data,
                        KeyCode::Digit5 => self.page = ShowcasePage::Overlays,
                        KeyCode::KeyT => {
                            self.dark_mode = !self.dark_mode;
                            self.apply_theme(ctx);
                        }
                        KeyCode::KeyD => {
                            self.density = match self.density {
                                Density::Compact => Density::Standard,
                                Density::Standard => Density::Comfortable,
                                Density::Comfortable => Density::Compact,
                            };
                            self.apply_theme(ctx);
                        }
                        KeyCode::KeyM => self.show_modal = !self.show_modal,
                        KeyCode::KeyC => {
                            self.context_menu = if self.context_menu.is_some() {
                                None
                            } else {
                                Some((480.0, 210.0))
                            };
                        }
                        KeyCode::KeyK => self.show_toast = !self.show_toast,
                        KeyCode::Escape => {
                            self.show_modal = false;
                            self.context_menu = None;
                            self.show_tooltip = false;
                            self.select_expanded = false;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn view(&self, ctx: &UiContext) -> Element {
        let t = &ctx.theme;
        let body = match self.page {
            ShowcasePage::Hero => pages::hero::view(self, ctx),
            ShowcasePage::Inputs => pages::inputs::view(self, ctx),
            ShowcasePage::Charts => pages::charts::view(self, ctx),
            ShowcasePage::Data => pages::data::view(self, ctx),
            ShowcasePage::Overlays => pages::overlays::view(self, ctx),
        };

        let mut root = col()
            .fill()
            .bg(t.bg_primary)
            .border(1.0, t.border_default)
            .clip()
            .child(chrome::render_titlebar(self, ctx))
            .child(chrome::render_toolbar(self, ctx))
            .child(
                col()
                    .w_full()
                    .flex_1()
                    .min_h(0.0)
                    .p(12.0)
                    .clip()
                    .child(body),
            )
            .child(chrome::render_statusbar(self, ctx));

        for overlay in chrome::render_overlays(self, ctx) {
            root = root.child(overlay);
        }
        root
    }
}

struct CliOpts {
    page: ShowcasePage,
    dark_mode: bool,
    density: Density,
    accent: AccentPreset,
    overlay: String,
    width: u32,
    height: u32,
    smoke_test: bool,
}

fn parse_cli() -> CliOpts {
    let args: Vec<String> = std::env::args().collect();
    let mut opts = CliOpts {
        page: ShowcasePage::Hero,
        dark_mode: true,
        density: Density::Standard,
        accent: AccentPreset::Sky,
        overlay: "none".to_string(),
        width: 1440,
        height: 900,
        smoke_test: false,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--smoke-test" => opts.smoke_test = true,
            "--page" if i + 1 < args.len() => {
                i += 1;
                opts.page = match args[i].as_str() {
                    "inputs" => ShowcasePage::Inputs,
                    "charts" => ShowcasePage::Charts,
                    "data" => ShowcasePage::Data,
                    "overlays" => ShowcasePage::Overlays,
                    _ => ShowcasePage::Hero,
                };
            }
            "--theme" if i + 1 < args.len() => {
                i += 1;
                opts.dark_mode = args[i] != "light";
            }
            "--density" if i + 1 < args.len() => {
                i += 1;
                opts.density = match args[i].as_str() {
                    "compact" => Density::Compact,
                    "comfortable" | "comfy" => Density::Comfortable,
                    _ => Density::Standard,
                };
            }
            "--accent" if i + 1 < args.len() => {
                i += 1;
                opts.accent = match args[i].as_str() {
                    "indigo" => AccentPreset::Indigo,
                    "emerald" => AccentPreset::Emerald,
                    "amber" => AccentPreset::Amber,
                    "rose" => AccentPreset::Rose,
                    _ => AccentPreset::Sky,
                };
            }
            "--overlay" if i + 1 < args.len() => {
                i += 1;
                opts.overlay = args[i].clone();
            }
            "--size" if i + 1 < args.len() => {
                i += 1;
                if let Some((w_s, h_s)) = args[i].split_once('x') {
                    if let (Ok(w), Ok(h)) = (w_s.parse::<u32>(), h_s.parse::<u32>()) {
                        opts.width = w.max(800);
                        opts.height = h.max(600);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    opts
}

fn main() {
    let opts = parse_cli();
    let mut app = ShowcaseApp::new();
    app.page = opts.page;
    app.dark_mode = opts.dark_mode;
    app.density = opts.density;
    app.accent = opts.accent;
    match opts.overlay.as_str() {
        "modal" => app.show_modal = true,
        "menu" => app.context_menu = Some((520.0, 220.0)),
        "toast" => app.show_toast = true,
        "tooltip" => app.show_tooltip = true,
        _ => {}
    }

    if opts.smoke_test {
        let all_pages = [
            ShowcasePage::Hero,
            ShowcasePage::Inputs,
            ShowcasePage::Charts,
            ShowcasePage::Data,
            ShowcasePage::Overlays,
        ];
        for dark in [true, false] {
            app.dark_mode = dark;
            let theme = if dark {
                ZTheme::obsidian_dark()
            } else {
                ZTheme::clean_light()
            }
            .with_density(app.density)
            .with_accent(app.accent.color(dark));
            let mut ctx = UiContext::new(theme);
            ctx.window_size = (opts.width as f32, opts.height as f32);

            for page in all_pages {
                app.page = page;
                app.show_modal = page == ShowcasePage::Overlays;
                let (nodes, quads, texts, imgs) =
                    run_headless_smoke_test(&app, &ctx, opts.width as f32, opts.height as f32);
                assert!(nodes > 20, "page {:?} produced too few nodes: {nodes}", page);
                assert!(quads > 10, "page {:?} produced too few quads: {quads}", page);
                assert!(texts > 10, "page {:?} produced too few texts: {texts}", page);
                println!(
                    "ui_showcase smoke-test [{:?} | dark={}]: nodes={} quads={} texts={} imgs={}",
                    page, dark, nodes, quads, texts, imgs
                );
            }
        }
        return;
    }

    let run_opts = RunOptions {
        title: "ZeroUI — Pure Rust GPU Component Showcase".to_string(),
        width: opts.width,
        height: opts.height,
        vsync: true,
        decorations: false,
        resizable: true,
    };
    if let Err(err) = run_with_options(run_opts, app) {
        eprintln!("ZeroUI Showcase error: {err}");
        std::process::exit(1);
    }
}
