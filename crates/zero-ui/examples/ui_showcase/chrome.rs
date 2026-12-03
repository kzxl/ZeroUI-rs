use crate::state::{
    AccentPreset, ShowcaseApp, ShowcasePage, ACT_CLOSE_MENU, ACT_CLOSE_MODAL, ACT_CONFIRM_MODAL,
    ACT_DENSITY_COMFORTABLE, ACT_DENSITY_COMPACT, ACT_DENSITY_STANDARD, ACT_DISMISS_TOAST,
    ACT_MENU_COPY, ACT_MENU_INSPECT, ACT_MENU_RESET, ACT_MENU_THEME, ACT_PAGE_CHARTS,
    ACT_PAGE_DATA, ACT_PAGE_HERO, ACT_PAGE_INPUTS, ACT_PAGE_OVERLAYS, ACT_TOGGLE_THEME,
    ACT_WIN_CLOSE, ACT_WIN_DRAG, ACT_WIN_MAX, ACT_WIN_MIN,
};
use zero_ui::{
    box_el, col, row, text, z_badge, z_button_ghost, z_button_primary, z_context_menu,
    z_divider_v, z_modal, z_segmented_control, z_status_pill, z_tabs, z_toast, z_tooltip,
    z_window_titlebar, CursorKind, Element, MenuItem, StatusTone, UiContext, ZButton, ZIcon,
};

pub fn render_titlebar(_app: &ShowcaseApp, ctx: &UiContext) -> Element {
    z_window_titlebar(
        "ZeroUI — Pure Rust GPU Component Showcase",
        ACT_WIN_DRAG,
        ACT_WIN_MIN,
        ACT_WIN_MAX,
        ACT_WIN_CLOSE,
        ctx.maximized,
        &ctx.theme,
    )
}

pub fn render_toolbar(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;

    let mut swatches = row().gap(5.0).items_center();
    for preset in AccentPreset::ALL {
        let active = app.accent == preset;
        let col_val = preset.color(t.is_dark);
        let ring = if active {
            t.text_primary
        } else {
            t.border_default
        };
        swatches = swatches.child(
            box_el()
                .w(15.0)
                .h(15.0)
                .rounded(8.0)
                .bg(col_val)
                .border(if active { 2.0 } else { 1.0 }, ring)
                .cursor(CursorKind::Pointer)
                .a11y_label(preset.label())
                .on_click(preset.action()),
        );
    }

    let density_ctrl = z_segmented_control(
        &[
            ("Compact", ACT_DENSITY_COMPACT),
            ("Standard", ACT_DENSITY_STANDARD),
            ("Comfy", ACT_DENSITY_COMFORTABLE),
        ],
        app.density_index(),
        t,
    );

    let theme_btn = ZButton::new(
        if t.is_dark { "Light" } else { "Dark" },
        ACT_TOGGLE_THEME,
        t,
    )
    .variant_secondary(t)
    .icon_left(if t.is_dark { ZIcon::Sun } else { ZIcon::Moon })
    .height(26.0)
    .build();

    row()
        .w_full()
        .h(42.0)
        .px(12.0)
        .gap(10.0)
        .no_shrink()
        .bg(t.bg_card)
        .border_bottom(1.0, t.border_subtle)
        .items_center()
        .child(z_badge("ZEROUI · PURE RUST", t.primary_accent, t.selection_fg))
        .child(box_el().flex_1().min_w(0.0).child(z_tabs(
            &[
                ("Overview", ACT_PAGE_HERO),
                ("Buttons & Inputs", ACT_PAGE_INPUTS),
                ("2D Vector & Charts", ACT_PAGE_CHARTS),
                ("10k DataGrid & Tree", ACT_PAGE_DATA),
                ("Overlays & States", ACT_PAGE_OVERLAYS),
            ],
            app.page.index(),
            t,
        )))
        .child(z_divider_v(t))
        .child(swatches)
        .child(density_ctrl)
        .child(theme_btn)
}

pub fn render_statusbar(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;
    let fp = &ctx.last_frame_profile;
    let frame_total = fp.view_ms + fp.layout_ms + fp.collect_ms + fp.render.gpu_submit_ms;

    row()
        .w_full()
        .h(26.0)
        .px(12.0)
        .gap(10.0)
        .no_shrink()
        .bg(t.bg_card)
        .border_top(1.0, t.border_subtle)
        .items_center()
        .justify_between()
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(z_status_pill(app.page.title(), StatusTone::Info, t))
                .child(
                    text(&app.status_msg)
                        .font_size(11.0)
                        .mono()
                        .color(t.text_secondary),
                ),
        )
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(
                    text("1-5 Pages · T Theme · D Density · M Modal · Right-Click Menu")
                        .font_size(10.5)
                        .color(t.text_muted),
                )
                .child(z_divider_v(t))
                .child(
                    text(format!(
                        "Nodes: {} | Culled: {} | {:.2} ms | {} | {:.0} FPS",
                        ctx.node_count, ctx.culled_count, frame_total, ctx.present_mode, ctx.fps
                    ))
                    .font_size(11.0)
                    .mono()
                    .color(t.primary_accent),
                ),
        )
}

pub fn render_overlays(app: &ShowcaseApp, ctx: &UiContext) -> Vec<Element> {
    let t = &ctx.theme;
    let mut layers = Vec::new();

    if app.show_tooltip {
        layers.push(z_tooltip(
            "GPU-instanced SDF rounded rect + cosmic-text glyph atlas",
            420.0,
            132.0,
            ctx.window_size,
            t,
        ));
    }

    if app.show_toast {
        layers.push(
            box_el()
                .absolute()
                .top((ctx.window_size.1 - 114.0).max(80.0))
                .left((ctx.window_size.0 - 344.0).max(20.0))
                .z_index(90)
                .child(z_toast(
                    "Pipeline Synced",
                    "4 GPU SDF pipelines active with 0 validation warnings.",
                    app.toast_tone,
                    Some(ACT_DISMISS_TOAST),
                    t,
                )),
        );
    }

    if let Some((mx, my)) = app.context_menu {
        let items = [
            Some(MenuItem {
                label: "Copy Telemetry Snapshot",
                shortcut: Some("Ctrl+C"),
                action: ACT_MENU_COPY,
                danger: false,
                disabled: false,
            }),
            Some(MenuItem {
                label: "Inspect Layout Bounds",
                shortcut: Some("F12"),
                action: ACT_MENU_INSPECT,
                danger: false,
                disabled: false,
            }),
            Some(MenuItem {
                label: if t.is_dark {
                    "Switch to Clean Light"
                } else {
                    "Switch to Obsidian Dark"
                },
                shortcut: Some("T"),
                action: ACT_MENU_THEME,
                danger: false,
                disabled: false,
            }),
            None,
            Some(MenuItem {
                label: "Reset Demo State",
                shortcut: Some("Esc"),
                action: ACT_MENU_RESET,
                danger: true,
                disabled: false,
            }),
        ];
        layers.push(z_context_menu(
            &items,
            mx,
            my,
            ctx.window_size,
            ACT_CLOSE_MENU,
            t,
        ));
    }

    if app.show_modal {
        let body = col()
            .w_full()
            .gap(8.0)
            .child(
                text("Confirm GPU Pipeline & Theme Snapshot")
                    .font_size(12.5)
                    .bold()
                    .color(t.text_primary),
            )
            .child(
                text("This modal uses z_modal() with absolute backdrop positioning, stop_pointer(), focus_trap(), and elevation_overlay().")
                    .font_size(12.0)
                    .color(t.text_secondary),
            )
            .child(
                row()
                    .w_full()
                    .p(10.0)
                    .gap(8.0)
                    .rounded(6.0)
                    .bg(t.bg_input)
                    .border(1.0, t.border_subtle)
                    .justify_between()
                    .items_center()
                    .child(
                        text(format!(
                            "Active Theme: {} · Accent: {}",
                            if t.is_dark { "Obsidian Dark" } else { "Clean Light" },
                            app.accent.label()
                        ))
                        .font_size(11.5)
                        .mono()
                        .color(t.text_primary),
                    )
                    .child(z_status_pill("FOCUS TRAPPED", StatusTone::Success, t)),
            );

        let footer = row()
            .gap(8.0)
            .child(z_button_ghost("Cancel", ACT_CLOSE_MODAL, t))
            .child(z_button_primary("Apply Snapshot", ACT_CONFIRM_MODAL, t));

        layers.push(z_modal(
            "ZeroUI Modal Dialog",
            body,
            footer,
            ACT_CLOSE_MODAL,
            t,
        ));
    }

    layers
}

pub fn page_from_action(action: u64) -> Option<ShowcasePage> {
    if action == ACT_PAGE_HERO {
        Some(ShowcasePage::Hero)
    } else if action == ACT_PAGE_INPUTS {
        Some(ShowcasePage::Inputs)
    } else if action == ACT_PAGE_CHARTS {
        Some(ShowcasePage::Charts)
    } else if action == ACT_PAGE_DATA {
        Some(ShowcasePage::Data)
    } else if action == ACT_PAGE_OVERLAYS {
        Some(ShowcasePage::Overlays)
    } else {
        None
    }
}
