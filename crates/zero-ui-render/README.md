# `zero-ui-render`

Cross-platform 4-pipeline instanced `wgpu` GPU renderer and `cosmic-text` glyph atlas engine for `ZeroUI-rs`.

## Pipelines

1. **SDF Rounded-Rect Pipeline**: Pixel-edge snapped rounded rectangles with linear gradients, shadows, per-side borders, and rounded clipping
2. **2D SDF Vector Canvas Pipeline**: Analytical line, circle, arc, ring, quadratic Bézier, and rounded-rect primitives
3. **Mipmapped Image Pipeline**: Direct `zero-image` BGRA texture uploader with in-place handle reuse and channel isolation
4. **Crisp Glyph Pipeline**: Nearest-sampled `2048x2048` `R8Unorm` atlas with `cosmic-text` shaping, dual-polarity sRGB stem compensation, and O(1) ellipsis cache

## Usage

```toml
[dependencies]
zero-ui-render = { git = "https://github.com/kzxl/ZeroUI-rs.git", tag = "v0.1.0" }
```
