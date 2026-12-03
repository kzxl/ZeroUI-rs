use crate::state::{
    ShowcaseApp, ACT_EMPTY_CTA, ACT_LIST_BASE, ACT_OPEN_MODAL, ACT_PAGE_HERO, ACT_RETRY_ERROR,
    ACT_TOGGLE_MENU, ACT_TOGGLE_TOAST, ACT_TOGGLE_TOOLTIP,
};
use zero_ui::{
    box_el, col, row, spacer, z_alert, z_badge, z_breadcrumb, z_button_primary, z_button_secondary,
    z_empty_state, z_error_state, z_list_item, z_skeleton_rows, z_status_pill, CardStyle, Element,
    StatusTone, UiContext, ZButton, ZCard, ZIcon,
};

pub fn view(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;

    let header = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(z_breadcrumb(
            &[
                ("ZeroUI", Some(ACT_PAGE_HERO)),
                ("Overlays & 4-State Matrix", None),
            ],
            t,
        ))
        .child(z_status_pill(
            "Z-INDEX PORTALS + ELEVATION SHADOWS",
            StatusTone::Info,
            t,
        ));

    let launchers = ZCard::new(t)
        .title("Floating Overlays & Semantic Tones")
        .subtitle("z_modal (focus_trap + stop_pointer), z_context_menu, z_toast, z_tooltip & StatusTone badges")
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(z_button_primary("Open Modal (M)", ACT_OPEN_MODAL, t))
                .child(z_button_secondary(
                    if app.context_menu.is_some() {
                        "Close Context Menu"
                    } else {
                        "Open Context Menu (C)"
                    },
                    ACT_TOGGLE_MENU,
                    t,
                ))
                .child(
                    ZButton::new(
                        if app.show_toast {
                            "Hide Toast (K)"
                        } else {
                            "Show Toast (K)"
                        },
                        ACT_TOGGLE_TOAST,
                        t,
                    )
                    .variant_subtle(t)
                    .icon_left(ZIcon::CheckCircle)
                    .build(),
                )
                .child(z_button_secondary(
                    if app.show_tooltip {
                        "Hide Tooltip"
                    } else {
                        "Show Tooltip"
                    },
                    ACT_TOGGLE_TOOLTIP,
                    t,
                ))
                .child(spacer())
                .child(z_badge("NEUTRAL", t.bg_input, t.text_secondary))
                .child(z_status_pill("INFO", StatusTone::Info, t))
                .child(z_status_pill("SUCCESS", StatusTone::Success, t))
                .child(z_status_pill("WARNING", StatusTone::Warning, t))
                .child(z_status_pill("DANGER", StatusTone::Danger, t)),
        )
        .build()
        .w_full();

    let populated_card = ZCard::new(t)
        .style(CardStyle::elevated(t))
        .title("1. Populated State (Elevated Card)")
        .subtitle("CardStyle::elevated with interactive z_list_item selection")
        .child(z_list_item(
            "Servo Axis-X Controller",
            "EtherCAT 1kHz · CoE CiA-402",
            "0.14 ms",
            app.list_selected == 0,
            ACT_LIST_BASE,
            t,
        ))
        .child(z_list_item(
            "Optical Inspection Cam",
            "ZeroImage AVX2 + Mipmapped Upload",
            "1.82 ms",
            app.list_selected == 1,
            ACT_LIST_BASE + 1,
            t,
        ))
        .child(z_list_item(
            "Glyph Atlas Shaper",
            "cosmic-text 2048x2048 R8Unorm",
            "0.04 ms",
            app.list_selected == 2,
            ACT_LIST_BASE + 2,
            t,
        ))
        .build();

    let loading_card = ZCard::new(t)
        .title("2. Loading State (Skeleton Rows)")
        .subtitle("z_skeleton_rows displayed for async tasks > 300ms")
        .child(
            box_el()
                .w_full()
                .p(8.0)
                .rounded(t.radius_md)
                .bg(t.bg_primary)
                .border(1.0, t.border_subtle)
                .child(z_skeleton_rows(4, t)),
        )
        .build()
        .flex_1()
        .h_full();

    let empty_card = ZCard::new(t)
        .title("3. Empty State (Actionable CTA)")
        .subtitle("z_empty_state with clear guidance and recovery action")
        .child(z_empty_state(
            "No Offline Nodes Detected",
            "All 10,000 telemetry endpoints are streaming within target latency.",
            Some(("Open 10k DataGrid", ACT_EMPTY_CTA)),
            t,
        ))
        .build()
        .flex_1()
        .h_full();

    let error_card = ZCard::new(t)
        .title("4. Error State (Cause + Retry)")
        .subtitle("z_error_state with semantic danger border and Retry CTA")
        .child(z_error_state(
            "Gateway Handshake Timed Out",
            "PLC bridge 10.0.4.18 did not respond within 3000ms. Verify subnet link.",
            Some(("Retry Connection", ACT_RETRY_ERROR)),
            t,
        ))
        .build()
        .flex_1()
        .h_full();

    let matrix = col()
        .w_full()
        .flex_1()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_1()
                .gap(12.0)
                .child(populated_card.flex_1().h_full())
                .child(loading_card),
        )
        .child(
            row()
                .w_full()
                .flex_1()
                .gap(12.0)
                .child(empty_card)
                .child(error_card),
        );

    let alerts = col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .child(box_el().flex_1().min_w(0.0).child(z_alert(
                    "Info Banner",
                    "Instant theme & density switching preserves all retained tree nodes.",
                    StatusTone::Info,
                    t,
                )))
                .child(box_el().flex_1().min_w(0.0).child(z_alert(
                    "Success Banner",
                    "All 4 GPU SDF pipelines compiled with zero WGSL validation warnings.",
                    StatusTone::Success,
                    t,
                ))),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .child(box_el().flex_1().min_w(0.0).child(z_alert(
                    "Warning Banner",
                    "Right-click anywhere on the canvas to spawn z_context_menu at pointer.",
                    StatusTone::Warning,
                    t,
                )))
                .child(box_el().flex_1().min_w(0.0).child(z_alert(
                    "Danger Banner",
                    "Destructive actions use semantic danger contrast >= 4.5:1 WCAG AA.",
                    StatusTone::Danger,
                    t,
                ))),
        );

    col()
        .fill()
        .gap(10.0)
        .child(header)
        .child(launchers)
        .child(matrix)
        .child(alerts)
}
