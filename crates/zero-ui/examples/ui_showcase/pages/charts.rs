use crate::state::{
    ShowcaseApp, ACT_DONUT_CLICK, ACT_KNOB_0, ACT_KNOB_1, ACT_KNOB_2, ACT_KNOB_3, ACT_PAGE_HERO,
};
use zero_ui::{
    box_el, col, row, spacer, text, z_breadcrumb, z_divider_h, z_donut_chart, z_histogram_bars,
    z_knob, z_radial_gauge, z_sparkline_auto, z_status_pill, Color, Element, StatusTone,
    UiContext, ZCard,
};

pub fn view(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;
    let violet = if t.is_dark {
        Color::hex(0xA78BFA)
    } else {
        Color::hex(0x7C3AED)
    };
    let cyan = if t.is_dark {
        Color::hex(0x22D3EE)
    } else {
        Color::hex(0x0891B2)
    };

    let header = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(z_breadcrumb(
            &[
                ("ZeroUI", Some(ACT_PAGE_HERO)),
                ("2D Vector Canvas & Telemetry", None),
            ],
            t,
        ))
        .child(z_status_pill(
            "INSTANCED SDF VECTOR PIPELINE",
            StatusTone::Info,
            t,
        ));

    let gauges_row = row()
        .w_full()
        .gap(10.0)
        .no_shrink()
        .child(
            ZCard::new(t)
                .title("GPU Compute")
                .subtitle("Shader occupancy")
                .child(
                    row()
                        .w_full()
                        .justify_center()
                        .child(z_radial_gauge("Load", "68%", 0.68, 86.0, t.primary_accent, t)),
                )
                .build()
                .flex_1(),
        )
        .child(
            ZCard::new(t)
                .title("Glyph Atlas")
                .subtitle("2048x2048 R8Unorm")
                .child(
                    row()
                        .w_full()
                        .justify_center()
                        .child(z_radial_gauge("Cache", "99%", 0.99, 86.0, t.success, t)),
                )
                .build()
                .flex_1(),
        )
        .child(
            ZCard::new(t)
                .title("Frame Budget")
                .subtitle("Target 8.33 ms")
                .child(
                    row()
                        .w_full()
                        .justify_center()
                        .child(z_radial_gauge("Usage", "28%", 0.28, 86.0, t.warning, t)),
                )
                .build()
                .flex_1(),
        )
        .child(
            ZCard::new(t)
                .title("SDF Vector Ops")
                .subtitle("Zero CPU raster")
                .child(
                    row()
                        .w_full()
                        .justify_center()
                        .child(z_radial_gauge("Batch", "84%", 0.84, 86.0, violet, t)),
                )
                .build()
                .flex_1(),
        );

    let segments = [
        ("SDF Quads", 46.0f32, t.primary_accent),
        ("Glyph Atlas", 28.0f32, t.success),
        ("2D Vectors", 16.0f32, t.warning),
        ("Images", 10.0f32, violet),
    ];
    let slices: Vec<(f32, Color)> = segments.iter().map(|&(_, v, c)| (v, c)).collect();

    let mut legend = col().flex_1().gap(5.0);
    for (idx, &(label, val, col_val)) in segments.iter().enumerate() {
        let active = idx == app.donut_highlight;
        legend = legend.child(
            row()
                .w_full()
                .px(6.0)
                .py(2.0)
                .rounded(4.0)
                .bg(if active {
                    t.selection_bg
                } else {
                    Color::TRANSPARENT
                })
                .gap(8.0)
                .items_center()
                .child(box_el().w(8.0).h(8.0).rounded(4.0).bg(col_val))
                .child(text(label).font_size(11.5).color(t.text_primary))
                .child(spacer())
                .child(
                    text(format!("{val:.0}%"))
                        .font_size(11.5)
                        .mono()
                        .bold()
                        .color(if active {
                            t.primary_accent
                        } else {
                            t.text_muted
                        }),
                ),
        );
    }

    let donut_knobs_card = ZCard::new(t)
        .title("Ring Hit-Test Donut & Interactive Knobs")
        .subtitle("Click donut ring or drag knobs vertically/horizontally")
        .child(
            row()
                .w_full()
                .gap(14.0)
                .items_center()
                .child(z_donut_chart(
                    slices,
                    108.0,
                    16.0,
                    Some(ACT_DONUT_CLICK),
                    t,
                ))
                .child(legend),
        )
        .child(z_divider_h(t))
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(z_knob(
                    &format!("Gain {:.0}%", app.knobs[0] * 100.0),
                    app.knobs[0],
                    54.0,
                    ACT_KNOB_0,
                    t,
                ))
                .child(z_knob(
                    &format!("Bias {:.0}%", app.knobs[1] * 100.0),
                    app.knobs[1],
                    54.0,
                    ACT_KNOB_1,
                    t,
                ))
                .child(z_knob(
                    &format!("Damp {:.0}%", app.knobs[2] * 100.0),
                    app.knobs[2],
                    54.0,
                    ACT_KNOB_2,
                    t,
                ))
                .child(z_knob(
                    &format!("Clip {:.0}%", app.knobs[3] * 100.0),
                    app.knobs[3],
                    54.0,
                    ACT_KNOB_3,
                    t,
                )),
        )
        .build()
        .flex_1();

    let spark_hist_card = ZCard::new(t)
        .title("Sparklines & 48-Bar GPU Histogram")
        .subtitle("z_sparkline_auto (area + line) & z_histogram_bars")
        .child(
            row()
                .w_full()
                .justify_between()
                .child(
                    text("Throughput Area (k ops/s)")
                        .font_size(11.0)
                        .color(t.text_secondary),
                )
                .child(
                    text("79.0 k/s")
                        .font_size(11.0)
                        .mono()
                        .bold()
                        .color(t.primary_accent),
                ),
        )
        .child(z_sparkline_auto(
            app.spark_series_a.clone(),
            54.0,
            t.primary_accent,
            true,
            t,
        ))
        .child(
            row()
                .w_full()
                .justify_between()
                .child(
                    text("Sensor Signal Line (dB)")
                        .font_size(11.0)
                        .color(t.text_secondary),
                )
                .child(
                    text("75.0 dB")
                        .font_size(11.0)
                        .mono()
                        .bold()
                        .color(t.success),
                ),
        )
        .child(z_sparkline_auto(
            app.spark_series_b.clone(),
            54.0,
            t.success,
            false,
            t,
        ))
        .child(
            text("Luma / Spectrum Distribution (48 bins)")
                .font_size(11.0)
                .color(t.text_secondary),
        )
        .child(z_histogram_bars(&app.histogram_bins, 64.0, t))
        .build()
        .flex_1();

    let grid_col = t.border_default.with_alpha(0.32);
    let accent = t.primary_accent;
    let success = t.success;
    let warning = t.warning;
    let text_col = t.text_muted;
    let handle_fill = t.bg_card;

    let vector_studio = ZCard::new(t)
        .title("Analytical 2D SDF Vector Studio (Element::custom_paint)")
        .subtitle("GPU-evaluated lines, circles, arcs, triangles, polygon_fill, quad_bezier & cubic_bezier")
        .child(
            box_el()
                .w_full()
                .flex_1()
                .min_h(160.0)
                .rounded(t.radius_md)
                .bg(t.bg_input)
                .border(1.0, t.border_subtle)
                .clip()
                .custom_paint(move |ctx| {
                    let w = ctx.rect.w;
                    let h = ctx.rect.h;
                    if w < 100.0 || h < 60.0 {
                        return;
                    }
                    // Subtle grid
                    let step = 32.0;
                    let mut gx = step;
                    while gx < w {
                        ctx.line((gx, 0.0), (gx, h), 1.0, grid_col);
                        gx += step;
                    }
                    let mut gy = step;
                    while gy < h {
                        ctx.line((0.0, gy), (w, gy), 1.0, grid_col);
                        gy += step;
                    }

                    ctx.vectors(|p| {
                        // Left: Cubic Bezier spline with tangent handles
                        let p0 = (32.0, h * 0.72);
                        let c1 = (w * 0.14, h * 0.16);
                        let c2 = (w * 0.28, h * 0.88);
                        let p3 = (w * 0.40, h * 0.28);
                        p.line(p0, c1, 1.0, warning.with_alpha(0.55));
                        p.line(p3, c2, 1.0, warning.with_alpha(0.55));
                        p.cubic_bezier(p0, c1, c2, p3, 2.5, accent);
                        for pt in [p0, p3] {
                            p.circle(pt, 4.5, accent, 1.5, handle_fill);
                        }
                        for ctrl in [c1, c2] {
                            p.circle(ctrl, 4.0, handle_fill, 1.6, warning);
                        }

                        // Center: Concentric SDF arcs + quad bezier wave
                        let cc = (w * 0.58, h * 0.52);
                        p.arc(cc, 46.0, -140.0, 260.0, 5.0, accent);
                        p.arc(cc, 33.0, -90.0, 220.0, 4.0, success);
                        p.arc(cc, 20.0, 20.0, 200.0, 3.5, violet);
                        p.circle_fill(cc, 5.5, cyan);

                        // Right: Polygon & Triangle SDF primitives + quad bezier
                        let rx = w * 0.76;
                        let ry = h * 0.50;
                        let hex = [
                            (rx, ry - 42.0),
                            (rx + 36.0, ry - 20.0),
                            (rx + 36.0, ry + 20.0),
                            (rx, ry + 42.0),
                            (rx - 36.0, ry + 20.0),
                            (rx - 36.0, ry - 20.0),
                        ];
                        p.polygon_fill(&hex, accent.with_alpha(0.16));
                        p.polyline(&hex, 1.8, accent, true);
                        p.triangle(
                            (rx + 84.0, ry - 34.0),
                            (rx + 124.0, ry + 32.0),
                            (rx + 46.0, ry + 32.0),
                            success.with_alpha(0.22),
                            2.0,
                            success,
                        );
                        p.quad_bezier(
                            (rx + 48.0, ry - 30.0),
                            (rx + 96.0, ry - 60.0),
                            (rx + 132.0, ry - 12.0),
                            2.2,
                            warning,
                        );
                    });

                    ctx.text(14.0, 10.0, 220.0, "Cubic Bezier + Handles", 11.0, text_col, false, true);
                    ctx.text(w * 0.50, 10.0, 200.0, "Concentric SDF Arcs", 11.0, text_col, false, true);
                    ctx.text(w * 0.72, 10.0, 240.0, "Polygon + Triangle + QuadBezier", 11.0, text_col, false, true);
                }),
        )
        .build()
        .w_full()
        .flex_1();

    col()
        .fill()
        .gap(10.0)
        .child(header)
        .child(gauges_row)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .child(donut_knobs_card)
                .child(spark_hist_card),
        )
        .child(vector_studio)
}
