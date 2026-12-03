use crate::state::{
    ShowcaseApp, ACT_BTN_CANCEL, ACT_BTN_DEPLOY, ACT_BTN_EXPORT, ACT_BTN_GRADIENT, ACT_BTN_INSPECT,
    ACT_BTN_RESET, ACT_CHECK_A11Y, ACT_CHECK_GPU, ACT_INPUT_PASS, ACT_INPUT_STYLED, ACT_PAGE_HERO,
    ACT_RADIO_0, ACT_RADIO_1, ACT_RADIO_2, ACT_SEG_0, ACT_SEG_1, ACT_SEG_2, ACT_SELECT_OPT_0,
    ACT_SELECT_OPT_1, ACT_SELECT_OPT_2, ACT_SELECT_TOGGLE, ACT_SLIDER_DEC, ACT_SLIDER_INC,
    ACT_SLIDER_TRACK, ACT_SWITCH_TELEMETRY, ACT_SWITCH_VSYNC, ACT_TEXTAREA_CODE, ACT_TOGGLE_GRID,
    ACT_TOGGLE_LIVE,
};
use zero_ui::{
    col, grid, row, spacer, text, z_badge, z_breadcrumb, z_button_danger, z_button_ghost,
    z_button_primary, z_button_secondary, z_checkbox, z_divider_h, z_icon, z_icon_button,
    z_radio_group, z_segmented_control, z_select, z_slider_draggable, z_status_pill, z_switch,
    z_text_input_styled, z_textarea, z_toggle_button, Color, Element, InputStyle, StatusTone,
    UiContext, ZButton, ZCard, ZIcon,
};

const ALL_ICONS: [(&str, ZIcon); 19] = [
    ("Check", ZIcon::Check),
    ("ChevDown", ZIcon::ChevronDown),
    ("ChevUp", ZIcon::ChevronUp),
    ("ChevLeft", ZIcon::ChevronLeft),
    ("ChevRight", ZIcon::ChevronRight),
    ("Close", ZIcon::Close),
    ("Plus", ZIcon::Plus),
    ("Minus", ZIcon::Minus),
    ("Search", ZIcon::Search),
    ("Filter", ZIcon::Filter),
    ("Folder", ZIcon::Folder),
    ("Image", ZIcon::Image),
    ("Info", ZIcon::Info),
    ("Sun", ZIcon::Sun),
    ("Moon", ZIcon::Moon),
    ("Settings", ZIcon::Settings),
    ("Alert", ZIcon::AlertTriangle),
    ("OkCircle", ZIcon::CheckCircle),
    ("XCircle", ZIcon::XCircle),
];

pub fn view(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;
    let grad_end = if t.is_dark {
        Color::hex(0x818CF8)
    } else {
        Color::hex(0x4F46E5)
    };

    let header = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(z_breadcrumb(
            &[
                ("ZeroUI", Some(ACT_PAGE_HERO)),
                ("Buttons, Inputs & Editors", None),
            ],
            t,
        ))
        .child(z_status_pill("IME + UNDO/REDO + A11Y", StatusTone::Info, t));

    let buttons_card = ZCard::new(t)
        .title("Button Matrix & Custom ZButton Builders")
        .subtitle("5 semantic variants, disabled state, GPU linear gradients & custom slots")
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(z_button_primary("Primary", ACT_BTN_DEPLOY, t))
                .child(z_button_secondary("Secondary", ACT_BTN_EXPORT, t))
                .child(
                    ZButton::new("Subtle", ACT_BTN_INSPECT, t)
                        .variant_subtle(t)
                        .build(),
                )
                .child(z_button_danger("Danger", ACT_BTN_RESET, t))
                .child(z_button_ghost("Ghost", ACT_BTN_CANCEL, t))
                .child(
                    ZButton::new("Disabled", ACT_BTN_CANCEL, t)
                        .variant_secondary(t)
                        .disabled(true)
                        .build(),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    ZButton::new("Gradient CTA", ACT_BTN_GRADIENT, t)
                        .icon_left(ZIcon::Plus)
                        .gradient(t.primary_accent, grad_end, 90.0)
                        .build(),
                )
                .child(
                    ZButton::new("Leading/Trailing", ACT_BTN_INSPECT, t)
                        .variant_secondary(t)
                        .icon_left(ZIcon::Settings)
                        .trailing(z_badge("v2", t.selection_bg, t.primary_accent))
                        .build(),
                )
                .child(
                    ZButton::new("Next Step", ACT_BTN_DEPLOY, t)
                        .variant_subtle(t)
                        .icon_right(ZIcon::ChevronRight)
                        .build(),
                ),
        )
        .child(z_divider_h(t))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(z_toggle_button(
                    "Live Sync",
                    app.toggle_live,
                    ACT_TOGGLE_LIVE,
                    t,
                ))
                .child(z_icon_button("+", app.toggle_grid, ACT_TOGGLE_GRID, t))
                .child(z_icon_button("#", !app.toggle_grid, ACT_TOGGLE_GRID, t))
                .child(spacer())
                .child(z_segmented_control(
                    &[
                        ("Compact", ACT_SEG_0),
                        ("Standard", ACT_SEG_1),
                        ("Audit", ACT_SEG_2),
                    ],
                    app.segment_idx,
                    t,
                )),
        )
        .build()
        .w_full();

    let mut icon_grid = grid(5).w_full().col_gap(8.0).row_gap(8.0);
    for (name, icon) in ALL_ICONS {
        icon_grid = icon_grid.child(
            row()
                .h(34.0)
                .px(8.0)
                .gap(6.0)
                .rounded(t.radius_md)
                .bg(t.bg_input)
                .border(1.0, t.border_subtle)
                .items_center()
                .child(z_icon(icon, 14.0, t.primary_accent))
                .child(
                    text(name)
                        .font_size(11.0)
                        .mono()
                        .truncate()
                        .color(t.text_secondary),
                ),
        );
    }

    let icons_card = ZCard::new(t)
        .title("ZIcon Geometric SDF & Symbol Set")
        .subtitle("All 19 built-in crisp icons (SDF Plus/Minus + centered glyphs)")
        .child(icon_grid)
        .build()
        .w_full()
        .flex_1();

    let editors_card = ZCard::new(t)
        .title("TextInput & Multi-Line TextArea Editors")
        .subtitle("Click to edit · Ctrl+A/C/X/V · Ctrl+Z/Y Undo/Redo · Word selection · UTF-8 IME")
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(
                    col()
                        .flex_1()
                        .gap(4.0)
                        .child(
                            text("Styled Search Input")
                                .font_size(11.5)
                                .color(t.text_secondary),
                        )
                        .child(
                            z_text_input_styled(
                                &app.styled_input,
                                "Enter search phrase...",
                                ACT_INPUT_STYLED,
                                Some(z_icon(ZIcon::Search, 12.0, t.text_muted)),
                                Some(z_badge("UTF-8", t.selection_bg, t.primary_accent)),
                                &InputStyle::standard(t),
                                t,
                            )
                            .w_full(),
                        ),
                )
                .child(
                    col()
                        .flex_1()
                        .gap(4.0)
                        .child(
                            text("Password Token Input")
                                .font_size(11.5)
                                .color(t.text_secondary),
                        )
                        .child(
                            z_text_input_styled(
                                &app.password_input,
                                "Secret key...",
                                ACT_INPUT_PASS,
                                Some(z_icon(ZIcon::Info, 12.0, t.text_muted)),
                                Some(z_badge("MASKED", t.bg_hover, t.text_secondary)),
                                &InputStyle::standard(t),
                                t,
                            )
                            .w_full(),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    text("Multi-Line TextArea (Scrollable + Ln/Col Footer)")
                        .font_size(11.5)
                        .color(t.text_secondary),
                )
                .child(z_textarea(
                    &app.code_editor,
                    "Write Rust UI builder code...",
                    6,
                    ACT_TEXTAREA_CODE,
                    t,
                )),
        )
        .build()
        .w_full();

    let selection_card = ZCard::new(t)
        .title("Selection, Toggles & Range Controls")
        .subtitle("Keyboard & pointer drag bindings with AccessKit roles")
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(
                    col()
                        .flex_1()
                        .gap(6.0)
                        .child(z_checkbox(
                            "Enable GPU SDF anti-aliasing",
                            app.checkbox_gpu,
                            ACT_CHECK_GPU,
                            t,
                        ))
                        .child(z_checkbox(
                            "Publish AccessKit UIA tree",
                            app.checkbox_a11y,
                            ACT_CHECK_A11Y,
                            t,
                        ))
                        .child(z_switch(
                            "Adaptive VSync present",
                            app.switch_vsync,
                            ACT_SWITCH_VSYNC,
                            t,
                        ))
                        .child(z_switch(
                            "Telemetry frame profiling",
                            app.switch_telemetry,
                            ACT_SWITCH_TELEMETRY,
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
                            "Target Region",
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
        .child(z_slider_draggable(
            "Pipeline Resolution Scale (%)",
            app.slider_val,
            0.0,
            100.0,
            ACT_SLIDER_TRACK,
            ACT_SLIDER_DEC,
            ACT_SLIDER_INC,
            t,
        ))
        .build()
        .w_full()
        .flex_1();

    col()
        .fill()
        .gap(10.0)
        .child(header)
        .child(
            row()
                .w_full()
                .flex_1()
                .gap(12.0)
                .child(col().flex_1().h_full().gap(10.0).child(buttons_card).child(icons_card))
                .child(col().flex_1().h_full().gap(10.0).child(editors_card).child(selection_card)),
        )
}
