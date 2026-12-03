# `zero-ui-core`

Headless retained-arena UI tree, `zero-layout` Flexbox/Grid layout engine, Living Slate `ZTheme` design tokens, 2D `CanvasPainter`, analytical hit-testing, and accessibility tree snapshot for `ZeroUI-rs`.

## Modules

- **`tree` & `element`**: Flat-arena `UiTree`, `RelayoutBoundaries`, zero-relayout scroll, viewport culling, `.portal()` overlays, reverse paint-order hit-testing
- **`style` & `theme`**: `ZTheme` (`Density`, radius/focus tokens), linear gradients, hover/active/focus state styles
- **`canvas` & `custom_paint`**: `CanvasPainter` vector ops and `CustomPaint` / `PaintCtx`
- **`anim`**: `Tween` and `Spring` animations + `clamp_overlay_pos`
- **`a11y`**: `A11yProps`, `A11yRole`, `A11ySnapshot` delta diffing

## Usage

```toml
[dependencies]
zero-ui-core = { git = "https://github.com/kzxl/ZeroUI-rs.git", tag = "v0.1.0" }
```
