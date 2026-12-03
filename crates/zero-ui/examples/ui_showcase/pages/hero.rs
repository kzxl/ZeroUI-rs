use crate::state::{
    ShowcaseApp, ACT_BTN_CANCEL, ACT_BTN_DEPLOY, ACT_BTN_EXPORT, ACT_BTN_GRADIENT, ACT_BTN_INSPECT,
    ACT_BTN_RESET, ACT_CHECK_GPU, ACT_DONUT_CLICK, ACT_GRID_ROW_BASE, ACT_INPUT_SEARCH,
    ACT_KNOB_0, ACT_KNOB_1, ACT_PAGE_CHARTS, ACT_PAGE_DATA, ACT_PAGE_HERO, ACT_PAGE_INPUTS,
    ACT_RADIO_0, ACT_RADIO_1, ACT_RADIO_2, ACT_SEG_0, ACT_SEG_1, ACT_SEG_2, ACT_SELECT_OPT_0,
    ACT_SELECT_OPT_1, ACT_SELECT_OPT_2, ACT_SELECT_TOGGLE, ACT_SLIDER_DEC, ACT_SLIDER_INC,
    ACT_SLIDER_TRACK, ACT_SWITCH_TELEMETRY, ACT_TOGGLE_GRID, ACT_TOGGLE_LIVE,
};
use zero_ui::{
    box_el, col, row, spacer, text, z_alert, z_badge, z_breadcrumb, z_button_danger,
    z_button_ghost, z_button_primary, z_button_secondary, z_checkbox, z_data_grid,
    z_data_grid_row_cells, z_divider_h, z_donut_chart, z_icon, z_icon_button, z_knob, z_kpi_card,
    z_progress_bar, z_radial_gauge, z_radio_group, z_segmented_control, z_select,
    z_slider_draggable, z_sparkline_auto, z_status_pill, z_switch, z_text_input_styled,
    z_toggle_button, Color, DataGridColumn, DataGridConfig, Element, InputStyle, StatusTone,
    TextAlign, UiContext, ZButton, ZCard, ZIcon,
};

pub fn view(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;
    let accent_alt = if t.is_dark {
        Color::hex(0x818CF8)
    } else {
        Color::hex(0x4F46E5)
    };

    let header_bar = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(z_breadcrumb(
            &[("ZeroUI", Some(ACT_PAGE_HERO)), ("Component Overview", None)],
            t,
        ))
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(z_status_pill("PURE RUST", StatusTone::Info, t))
                .child(z_status_pill("4 WGSL PIPELINES", StatusTone::Success, t))
                .child(z_status_pill("ACCESSKIT UIA", StatusTone::Neutral, t)),
        );

    let kpi_strip = row()
        .w_full()
        .gap(10.0)
        .no_shrink()
        .child(z_kpi_card(
            "Widget Catalog",
            "45+ Controls",
            "Native",
            StatusTone::Info,
            t,
        ))
        .child(z_kpi_card(
            "GPU SDF Render",
            "4 Pipelines",
            "120+ FPS",
            StatusTone::Success,
            t,
        ))
        .child(z_kpi_card(
            "Virtual DataGrid",
            "10,000 Rows",
            "O(1) DOM",
            StatusTone::Warning,
            t,
        ))
        .child(z_kpi_card(
            "Idle Power",
            "0% CPU/GPU",
            "Event-Driven",
            StatusTone::Success,
            t,
        ));

    // Top-Left: Buttons, Badges & Iconography
    let actions_card = ZCard::new(t)
        .title("Actions, Builders & Iconography")
        .subtitle("ZButton styles, GPU gradients, segmented control & ZIcon")
        .header_action(
            ZButton::new("All Inputs", ACT_PAGE_INPUTS, t)
                .variant_subtle(t)
                .icon_right(ZIcon::ChevronRight)
                .height(24.0)
                .build(),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .items_center()
                .child(z_button_primary("Deploy", ACT_BTN_DEPLOY, t))
                .child(z_button_secondary("Export", ACT_BTN_EXPORT, t))
                .child(
                    ZButton::new("Inspect", ACT_BTN_INSPECT, t)
                        .variant_subtle(t)
                        .build(),
                )
                .child(z_button_danger("Reset", ACT_BTN_RESET, t))
                .child(z_button_ghost("Cancel", ACT_BTN_CANCEL, t)),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    ZButton::new("Build Release", ACT_BTN_GRADIENT, t)
                        .icon_left(ZIcon::Plus)
                        .gradient(t.primary_accent, accent_alt, 90.0)
                        .build(),
                )
                .child(z_toggle_button("Live Stream", app.toggle_live, ACT_TOGGLE_LIVE, t))
                .child(z_icon_button("#", app.toggle_grid, ACT_TOGGLE_GRID, t))
                .child(spacer())
                .child(z_segmented_control(
                    &[
                        ("Compact", ACT_SEG_0),
                        ("Std", ACT_SEG_1),
                        ("Audit", ACT_SEG_2),
                    ],
                    app.segment_idx,
                    t,
                )),
        )
        .child(z_divider_h(t))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(text("ZIcon:").font_size(11.5).mono().color(t.text_muted))
                .child(z_icon(ZIcon::Search, 14.0, t.text_primary))
                .child(z_icon(ZIcon::Filter, 14.0, t.text_primary))
                .child(z_icon(ZIcon::Folder, 14.0, t.primary_accent))
                .child(z_icon(ZIcon::Image, 14.0, t.primary_accent))
                .child(z_icon(ZIcon::Settings, 14.0, t.text_secondary))
                .child(z_icon(ZIcon::CheckCircle, 14.0, t.semantic_success_fg()))
                .child(z_icon(ZIcon::AlertTriangle, 14.0, t.semantic_warning_fg()))
                .child(z_icon(ZIcon::XCircle, 14.0, t.semantic_danger_fg()))
                .child(spacer())
                .child(z_badge("NEW", t.selection_bg, t.primary_accent))
                .child(z_badge("RUST", t.primary_accent, t.selection_fg)),
        )
        .build()
        .w_full();

    // Bottom-Left: Form Inputs & Interactive Controls
    let inputs_card = ZCard::new(t)
        .title("Inputs, Selection & Range Controls")
        .subtitle("UTF-8 IME TextInputState, Checkbox, Switch, Radio, Draggable Slider & Select")
        .child(
            z_text_input_styled(
                &app.search_input,
                "Search widgets, SKU, or telemetry...",
                ACT_INPUT_SEARCH,
                Some(z_icon(ZIcon::Search, 12.0, t.text_muted)),
                Some(z_badge("Ctrl+K", t.selection_bg, t.primary_accent)),
                &InputStyle::standard(t),
                t,
            )
            .w_full(),
        )
        .child(
            row()
                .w_full()
                .gap(14.0)
                .items_start()
                .child(
                    col()
                        .flex_1()
                        .gap(6.0)
                        .child(z_checkbox(
                            "GPU SDF Anti-Aliasing",
                            app.checkbox_gpu,
                            ACT_CHECK_GPU,
                            t,
                        ))
                        .child(z_switch(
                            "Real-time Telemetry",
                            app.switch_telemetry,
                            ACT_SWITCH_TELEMETRY,
                            t,
                        ))
                        .child(z_slider_draggable(
                            "Render Scale (%)",
                            app.slider_val,
                            0.0,
                            100.0,
                            ACT_SLIDER_TRACK,
                            ACT_SLIDER_DEC,
                            ACT_SLIDER_INC,
                            t,
                        )),
                )
                .child(
                    col()
                        .flex_1()
                        .gap(8.0)
                        .child(z_radio_group(
                            &[
                                ("Immediate (Uncapped)", ACT_RADIO_0),
                                ("Mailbox (Low-Latency)", ACT_RADIO_1),
                                ("AutoVsync (Tear-Free)", ACT_RADIO_2),
                            ],
                            app.radio_idx,
                            t,
                        ))
                        .child(z_select(
                            "Cluster Region",
                            app.region_label(),
                            app.select_expanded,
                            ACT_SELECT_TOGGLE,
                            &[
                                ("ap-southeast-1 (VN)", ACT_SELECT_OPT_0),
                                ("ap-northeast-1 (JP)", ACT_SELECT_OPT_1),
                                ("eu-central-1 (DE)", ACT_SELECT_OPT_2),
                            ],
                            t,
                        )),
                ),
        )
        .build()
        .w_full()
        .flex_1();

    // Top-Right: 2D GPU SDF Telemetry
    let donut_slices = vec![
        (46.0, t.primary_accent),
        (28.0, t.success),
        (16.0, t.warning),
        (10.0, accent_alt),
    ];
    let charts_card = ZCard::new(t)
        .title("2D GPU SDF Vector Gauges, Donut, Knobs & Sparkline")
        .subtitle("Analytical SDF arcs, HitRegion::Circle/Ring & responsive CustomPaint")
        .header_action(
            ZButton::new("Vector Studio", ACT_PAGE_CHARTS, t)
                .variant_subtle(t)
                .icon_right(ZIcon::ChevronRight)
                .height(24.0)
                .build(),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_center()
                .justify_between()
                .child(z_radial_gauge("GPU Load", "68%", 0.68, 78.0, t.primary_accent, t))
                .child(z_radial_gauge("Atlas Hit", "99%", 0.99, 78.0, t.success, t))
                .child(z_radial_gauge("Latency", "24%", 0.24, 78.0, t.warning, t))
                .child(z_donut_chart(
                    donut_slices,
                    78.0,
                    12.0,
                    Some(ACT_DONUT_CLICK),
                    t,
                ))
                .child(z_knob("Gain", app.knobs[0], 54.0, ACT_KNOB_0, t))
                .child(z_knob("Mix", app.knobs[1], 54.0, ACT_KNOB_1, t)),
        )
        .child(z_sparkline_auto(
            app.spark_series_a.clone(),
            60.0,
            t.primary_accent,
            true,
            t,
        ))
        .build()
        .w_full();

    // Bottom-Right: Virtualized DataGrid & Status Alert
    let cols = [
        DataGridColumn {
            title: "SKU",
            width: Some(86.0),
            mono: true,
            align: TextAlign::Left,
            sort_action: None,
        },
        DataGridColumn {
            title: "Controller",
            width: None,
            mono: false,
            align: TextAlign::Left,
            sort_action: None,
        },
        DataGridColumn {
            title: "Load",
            width: Some(92.0),
            mono: true,
            align: TextAlign::Left,
            sort_action: None,
        },
        DataGridColumn {
            title: "State",
            width: Some(74.0),
            mono: true,
            align: TextAlign::Center,
            sort_action: None,
        },
    ];
    let grid_cfg = DataGridConfig {
        total_rows: app.filtered_indices.len(),
        scroll_row: 0,
        visible_rows: 4,
        row_height: 26.0,
        sort_col: None,
        zebra: true,
        scroll_track_action: None,
    };

    let data_card = ZCard::new(t)
        .title("Virtualized DataGrid & Semantic Feedback")
        .subtitle("Custom per-cell widget slots (z_progress_bar + z_status_pill)")
        .header_action(
            ZButton::new("10k Grid", ACT_PAGE_DATA, t)
                .variant_subtle(t)
                .icon_right(ZIcon::ChevronRight)
                .height(24.0)
                .build(),
        )
        .child(
            box_el().w_full().h(160.0).child(z_data_grid(
                &cols,
                &grid_cfg,
                t,
                |vis_idx, striped| {
                    let orig = app.filtered_indices[vis_idx];
                    let r = &app.grid_rows[orig];
                    z_data_grid_row_cells(
                        &cols,
                        striped,
                        vis_idx == app.selected_row,
                        26.0,
                        Some(ACT_GRID_ROW_BASE + vis_idx as u64),
                        t,
                        |ci, _| match ci {
                            0 => text(&r.sku)
                                .font_size(11.5)
                                .mono()
                                .color(if vis_idx == app.selected_row {
                                    t.primary_accent
                                } else {
                                    t.text_primary
                                }),
                            1 => text(&r.name)
                                .font_size(11.5)
                                .w_full()
                                .truncate()
                                .color(t.text_primary),
                            2 => z_progress_bar("", r.load_pct / 100.0, r.status, t),
                            _ => z_status_pill(r.status_label, r.status, t),
                        },
                    )
                },
            )),
        )
        .child(z_alert(
            "ZeroUI 4-Pipeline GPU Renderer Active",
            "Nearest-sampled 2048x2048 R8Unorm glyph atlas + pixel-snapped SDF quads.",
            StatusTone::Success,
            t,
        ))
        .build()
        .w_full()
        .flex_1();

    col()
        .fill()
        .gap(10.0)
        .child(header_bar)
        .child(kpi_strip)
        .child(
            row()
                .w_full()
                .flex_1()
                .gap(12.0)
                .child(col().flex_1().h_full().gap(10.0).child(actions_card).child(inputs_card))
                .child(col().flex_1().h_full().gap(10.0).child(charts_card).child(data_card)),
        )
}
