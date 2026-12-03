# ZeroUI [Rust]

> **Sovereign GPU-accelerated cross-platform desktop UI framework in pure Rust (`winit` + 4-pipeline instanced `wgpu` SDF renderer + `zero-layout` Flexbox/Grid + `cosmic-text` + `zero-image`).**

[![Crates](https://img.shields.io/badge/Crates-4-0284c7.svg)](Cargo.toml)
[![Depends on](https://img.shields.io/badge/Media-ZeroMedia--rs-64748b.svg)](https://github.com/kzxl/ZeroMedia-rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

---

## UI Showcase

All screenshots below are rendered live by the pure-Rust `ui_showcase` example (`wgpu` 4-pipeline SDF renderer + `zero-layout` + `cosmic-text`) at `1440x900`:

![ZeroUI Pure-Rust Overview (Obsidian Dark)](docs/screenshots/01_hero_dark.png)

| Clean Light Theme | Buttons, 19 ZIcons & Editors |
| :---: | :---: |
| ![Clean Light Theme](docs/screenshots/02_hero_light.png) | ![Buttons, 19 ZIcons & Editors](docs/screenshots/03_inputs_dark.png) |
| **2D GPU SDF Vector Studio & Charts** | **10k Virtual DataGrid & TreeView** |
| ![2D GPU SDF Vector Studio & Charts](docs/screenshots/04_charts_dark.png) | ![10k Virtual DataGrid & TreeView](docs/screenshots/05_datagrid_tree_dark.png) |
| **4-State Matrix & Alerts** | **Focus-Trapped Modal Overlay** |
| ![4-State Matrix & Alerts](docs/screenshots/06_overlays_states_dark.png) | ![Focus-Trapped Modal Overlay](docs/screenshots/07_overlays_modal_dark.png) |

---

## Crates Overview

| Crate | Capabilities |
| :--- | :--- |
| **[`zero-layout`](crates/zero-layout)** | Zero-dependency sovereign Flexbox/Grid/Absolute layout engine with SoA `LayoutTree`, 2-tier `LayoutCache`, lazy shrinking `MinContent` sizing, and coordinate-preserving partial subtree relayout |
| **[`zero-ui-core`](crates/zero-ui-core)** | Retained flat-arena `UiTree`, `zero-layout` Flexbox/Grid layout, Living Slate `ZTheme` (`Density`, geometry/focus tokens), `CanvasPainter` 2D vector ops, `CustomPaint`, analytical `HitRegion` (`.hit_circle()`, `.hit_ring()`, `.hit_rounded()`, `.hit_test_fn()`), `Tween`/`Spring`, `.portal()` overlays, zero-relayout scroll, viewport culling, AccessKit diff snapshots |
| **[`zero-ui-render`](crates/zero-ui-render)** | 4-pipeline instanced `wgpu` renderer (pixel-edge snapped SDF rounded rects with gradients/shadows/per-side borders + analytical 2D SDF vector canvas + mipmapped image pipeline + Nearest-sampled crisp `2048x2048` R8Unorm glyph pipeline with `cosmic-text` shaping and O(1) ellipsis cache) |
| **[`zero-ui`](crates/zero-ui)** | Declarative Flutter-style builder, `ZWidget` trait, 45+ enterprise controls, 10k virtual DataGrid, multi-line `TextAreaState`, AccessKit UIA, `rfd` native dialogs, frameless chrome, slim `formats-core` imaging default (opt-in `formats-all`) |

See [`crates/zero-ui/README.md`](crates/zero-ui/README.md) for the full widget API reference and [`docs/DESKTOP_APP_ARCHITECTURE.md`](docs/DESKTOP_APP_ARCHITECTURE.md) for the canonical 4-layer MVU desktop app architecture.

---

## Installation

```toml
[dependencies]
zero-ui = { git = "https://github.com/kzxl/ZeroUI-rs.git", tag = "v0.1.0" }
```

To enable all 36+ image formats (`SVG`, `JXL`, `RAW`, `EXR`, `PSD`) instead of the slim `formats-core` default:

```toml
zero-ui = { git = "https://github.com/kzxl/ZeroUI-rs.git", tag = "v0.1.0", features = ["formats-all"] }
```

---

## Quick Start

```rust
use zero_ui::{
    col, row, text, z_button_primary, z_card, z_kpi_card, z_table_row, z_virtual_table,
    AppEvent, Element, StatusTone, TableColumn, UiContext, ZApplication,
};

struct DashboardApp {
    scroll_row: usize,
    active_count: usize,
}

impl ZApplication for DashboardApp {
    fn update(&mut self, event: AppEvent, _ctx: &mut UiContext) {
        if let AppEvent::Click(1) = event {
            self.scroll_row += 10;
        }
    }

    fn view(&self, ctx: &UiContext) -> Element {
        let t = &ctx.theme;
        col()
            .fill()
            .p(14.0)
            .gap(12.0)
            .bg(t.bg_primary)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(text(format!("Active Lines: {}", self.active_count)).bold().color(t.text_primary))
                    .child(z_button_primary("Next Page", 1, t)),
            )
            .child(
                z_card(Some("Production Metrics"), Some("Live GPU Dashboard"), t)
                    .child(z_kpi_card("Throughput", "12,480/s", "+8.2%", StatusTone::Success, t))
                    .child(z_virtual_table(
                        &[
                            TableColumn { title: "SKU", width: Some(110.0), mono: true },
                            TableColumn { title: "Item", width: None, mono: false },
                        ],
                        10_000,
                        self.scroll_row,
                        20,
                        26.0,
                        t,
                        |idx, striped| {
                            z_table_row(
                                &[("SKU-0001", Some(110.0), true), ("ZeroDrive Servo", None, false)],
                                idx == self.scroll_row,
                                striped,
                                26.0,
                                Some(1000 + idx as u64),
                                t,
                            )
                        },
                    )),
            )
    }
}
```

---

## Runnable Examples & Benchmarks

```powershell
# Full pure-Rust UI showcase (5 tabs, 45+ widgets, 2D SDF Vector Studio, Theme/Density/Accent switch)
cargo run --release -p zero-ui --example ui_showcase
cargo run --release -p zero-ui --example ui_showcase -- --smoke-test

# Interactive showcase (25+ controls, Dark/Light theme, 10k Virtual DataGrid)
cargo run --release -p zero-ui --example control_gallery
cargo run --release -p zero-ui --example control_gallery -- --smoke-test

# Native GPU image viewer (zero-image + EXIF + 48-bar histogram)
cargo run --release -p zero-ui --example zview_mini -- path/to/image.png

# ZeroUI (Rust) vs WinForms (.NET 8) Benchmark
pwsh -NoProfile -File benchmarks/run_bench.ps1
```

Verified measurements in [`benchmarks/BENCHMARK_RESULTS.md`](benchmarks/BENCHMARK_RESULTS.md):
- **500 Live Controls (120 frames)**: ZeroUI **5.045 ms avg** (`198.2 FPS`) vs WinForms **201.446 ms avg** (`5.0 FPS`) — **39.93x faster**
- **10,000-Row Virtual Grid Scroll + Filter**: ZeroUI **6.466 ms avg** (`154.7 FPS`) vs WinForms `VirtualMode` **70.241 ms avg** (`14.2 FPS`) — **10.86x faster**
- **Cold Startup (median of 5)**: ZeroUI **322.683 ms** (`239.96 MB` WS) vs WinForms **112.491 ms** (`48.11 MB` WS)

See [`benchmarks/UI_BOTTLENECK_ANALYSIS.md`](benchmarks/UI_BOTTLENECK_ANALYSIS.md) for per-stage profiler timings and optimization roadmap.

---

## Build & Test

```powershell
cargo test --workspace
```

---

## License

Licensed under the [MIT License](LICENSE).
