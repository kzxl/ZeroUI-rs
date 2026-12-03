use crate::cache::{dirty_flags, Avail, LayoutRect, RunMode, Size, SizeProbe};
use crate::style::{Align, FlexDir, FlexWrap, Justify, LayoutStyle, Length, Overflow, Position};
use crate::tree::{LayoutTree, NodeId};

#[inline]
fn clamp_opt(val: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let v = match max {
        Some(mx) => val.min(mx),
        None => val,
    };
    match min {
        Some(mn) => v.max(mn),
        None => v,
    }
}

#[inline]
fn resolve_axis_pair(
    known_w: Option<f32>,
    known_h: Option<f32>,
    style_w: Option<f32>,
    style_h: Option<f32>,
    aspect_ratio: Option<f32>,
) -> (Option<f32>, Option<f32>) {
    let mut w = known_w.or(style_w);
    let mut h = known_h.or(style_h);
    if let Some(ar) = aspect_ratio {
        if ar > 0.0 {
            match (w, h) {
                (Some(wv), None) => h = Some(wv / ar),
                (None, Some(hv)) => w = Some(hv * ar),
                _ => {}
            }
        }
    }
    (w, h)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn solve_node<F>(
    tree: &mut LayoutTree,
    id: NodeId,
    known_w: Option<f32>,
    known_h: Option<f32>,
    avail_w: Avail,
    avail_h: Avail,
    mode: RunMode,
    probe: SizeProbe,
    measure: &mut F,
) -> Size
where
    F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
{
    let idx = id.0 as usize;
    let is_clean_or_round_pending =
        (tree.dirty[idx] & (dirty_flags::SELF | dirty_flags::SUBTREE)) == 0;
    if is_clean_or_round_pending {
        if let Some(cached) = tree.caches[idx].get(known_w, known_h, avail_w, avail_h, mode, probe) {
            return cached;
        }
    } else if mode == RunMode::PerformLayout {
        tree.caches[idx].clear();
    }

    let mut style = tree.styles[idx];
    match probe {
        SizeProbe::Normal => {}
        SizeProbe::IgnoreWidth => {
            style.width = Length::Auto;
            style.min_width = Length::Auto;
        }
        SizeProbe::IgnoreHeight => {
            style.height = Length::Auto;
            style.min_height = Length::Auto;
        }
    }
    let has_children = !tree.children[idx].is_empty();

    let size = if !has_children {
        solve_leaf(id, &style, known_w, known_h, avail_w, avail_h, measure)
    } else if style.is_grid() {
        solve_grid(tree, id, &style, known_w, known_h, avail_w, avail_h, mode, measure)
    } else {
        solve_flex(tree, id, &style, known_w, known_h, avail_w, avail_h, mode, measure)
    };

    tree.caches[idx].store(known_w, known_h, avail_w, avail_h, mode, probe, size);
    if mode == RunMode::PerformLayout && probe == SizeProbe::Normal {
        tree.dirty[idx] = dirty_flags::NEEDS_ROUND;
    }
    size
}

fn solve_leaf<F>(
    id: NodeId,
    style: &LayoutStyle,
    known_w: Option<f32>,
    known_h: Option<f32>,
    avail_w: Avail,
    avail_h: Avail,
    measure: &mut F,
) -> Size
where
    F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
{
    let parent_w = avail_w.into_option();
    let parent_h = avail_h.into_option();
    let pad_w = style.padding.horiz();
    let pad_h = style.padding.vert();

    let min_w = style.min_width.resolve(parent_w);
    let max_w = style.max_width.resolve(parent_w);
    let min_h = style.min_height.resolve(parent_h);
    let max_h = style.max_height.resolve(parent_h);

    let style_w = style.width.resolve(parent_w);
    let style_h = style.height.resolve(parent_h);
    let (mut w_opt, mut h_opt) = resolve_axis_pair(known_w, known_h, style_w, style_h, style.aspect_ratio);

    w_opt = w_opt.map(|w| clamp_opt(w, min_w, max_w).max(pad_w));
    h_opt = h_opt.map(|h| clamp_opt(h, min_h, max_h).max(pad_h));

    if let (Some(w), Some(h)) = (w_opt, h_opt) {
        return Size { w, h };
    }

    let meas_known_w = w_opt.map(|w| (w - pad_w).max(0.0));
    let meas_known_h = h_opt.map(|h| (h - pad_h).max(0.0));
    let meas_avail_w = match w_opt {
        Some(w) => Avail::Definite((w - pad_w).max(0.0)),
        None => match max_w {
            Some(mx) => match avail_w {
                Avail::Definite(am) => Avail::Definite((am.min(mx) - pad_w).max(0.0)),
                Avail::MaxContent | Avail::MinContent => Avail::Definite((mx - pad_w).max(0.0)),
            },
            None => avail_w.maybe_sub(pad_w),
        },
    };
    let meas_avail_h = match h_opt {
        Some(h) => Avail::Definite((h - pad_h).max(0.0)),
        None => match max_h {
            Some(mx) => match avail_h {
                Avail::Definite(ah) => Avail::Definite((ah.min(mx) - pad_h).max(0.0)),
                Avail::MaxContent | Avail::MinContent => Avail::Definite((mx - pad_h).max(0.0)),
            },
            None => avail_h.maybe_sub(pad_h),
        },
    };

    let measured = measure(id, meas_known_w, meas_known_h, meas_avail_w, meas_avail_h);
    let (cw_opt, ch_opt) = resolve_axis_pair(
        w_opt,
        h_opt,
        Some(measured.w + pad_w),
        Some(measured.h + pad_h),
        style.aspect_ratio,
    );
    let raw_w = cw_opt.unwrap_or(measured.w + pad_w);
    let raw_h = ch_opt.unwrap_or(measured.h + pad_h);

    Size {
        w: clamp_opt(raw_w, min_w, max_w).max(pad_w),
        h: clamp_opt(raw_h, min_h, max_h).max(pad_h),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FlexItem {
    id: NodeId,
    style: LayoutStyle,
    margin_main_start: f32,
    margin_main_end: f32,
    margin_cross_start: f32,
    margin_cross_end: f32,
    style_main: Option<f32>,
    style_cross: Option<f32>,
    min_main: f32,
    max_main: Option<f32>,
    min_cross: Option<f32>,
    max_cross: Option<f32>,
    flex_basis: f32,
    hypothetical_main: f32,
    target_main: f32,
    target_cross: f32,
    frozen: bool,
    needs_auto_min: bool,
    stretch_known_cross: Option<f32>,
    eff_align: Align,
}

impl FlexItem {
    #[inline]
    fn margin_main(&self) -> f32 {
        self.margin_main_start + self.margin_main_end
    }

    #[inline]
    fn margin_cross(&self) -> f32 {
        self.margin_cross_start + self.margin_cross_end
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_flex<F>(
    tree: &mut LayoutTree,
    id: NodeId,
    style: &LayoutStyle,
    known_w: Option<f32>,
    known_h: Option<f32>,
    avail_w: Avail,
    avail_h: Avail,
    mode: RunMode,
    measure: &mut F,
) -> Size
where
    F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
{
    let is_row = matches!(style.direction, FlexDir::Row);
    let pad = style.padding;
    let pad_w = pad.horiz();
    let pad_h = pad.vert();
    let (pad_main, pad_cross) = if is_row { (pad_w, pad_h) } else { (pad_h, pad_w) };
    let (pad_main_start, pad_cross_start) = if is_row {
        (pad.left, pad.top)
    } else {
        (pad.top, pad.left)
    };

    let parent_w = avail_w.into_option();
    let parent_h = avail_h.into_option();

    let min_w = style.min_width.resolve(parent_w);
    let max_w = style.max_width.resolve(parent_w);
    let min_h = style.min_height.resolve(parent_h);
    let max_h = style.max_height.resolve(parent_h);

    let (mut w_opt, mut h_opt) = resolve_axis_pair(
        known_w,
        known_h,
        style.width.resolve(parent_w),
        style.height.resolve(parent_h),
        style.aspect_ratio,
    );
    w_opt = w_opt.map(|w| clamp_opt(w, min_w, max_w).max(pad_w));
    h_opt = h_opt.map(|h| clamp_opt(h, min_h, max_h).max(pad_h));

    let (outer_main_opt, outer_cross_opt) = if is_row { (w_opt, h_opt) } else { (h_opt, w_opt) };
    let (min_main, max_main, min_cross, max_cross) = if is_row {
        (min_w, max_w, min_h, max_h)
    } else {
        (min_h, max_h, min_w, max_w)
    };
    let (avail_main, avail_cross) = if is_row {
        (avail_w, avail_h)
    } else {
        (avail_h, avail_w)
    };

    let inner_main_opt = outer_main_opt.map(|m| (m - pad_main).max(0.0));
    let inner_cross_opt = outer_cross_opt.map(|c| (c - pad_cross).max(0.0));

    let child_avail_main = match inner_main_opt {
        Some(im) => Avail::Definite(im),
        None => match max_main {
            Some(mx) => match avail_main {
                Avail::Definite(am) => Avail::Definite((am.min(mx) - pad_main).max(0.0)),
                Avail::MaxContent | Avail::MinContent => Avail::Definite((mx - pad_main).max(0.0)),
            },
            None => avail_main.maybe_sub(pad_main),
        },
    };
    let child_avail_cross = match inner_cross_opt {
        Some(ic) => Avail::Definite(ic),
        None => match max_cross {
            Some(mx) => match avail_cross {
                Avail::Definite(ac) => Avail::Definite((ac.min(mx) - pad_cross).max(0.0)),
                Avail::MaxContent | Avail::MinContent => Avail::Definite((mx - pad_cross).max(0.0)),
            },
            None => avail_cross.maybe_sub(pad_cross),
        },
    };

    let gap_main = if is_row {
        style.resolved_col_gap()
    } else {
        style.resolved_row_gap()
    };
    let gap_cross = if is_row {
        style.resolved_row_gap()
    } else {
        style.resolved_col_gap()
    };

    let child_count = tree.children[id.0 as usize].len();
    let items_base = tree.scratch.flex_items.len();
    let abs_base = tree.scratch.node_ids.len();
    let lines_base = tree.scratch.lines.len();
    let cross_base = tree.scratch.floats.len();

    for ci in 0..child_count {
        let c_id = tree.children[id.0 as usize][ci];
        let cs = tree.styles[c_id.0 as usize];
        if cs.position == Position::Absolute {
            tree.scratch.node_ids.push(c_id);
            continue;
        }
        let (m_ms, m_me, m_cs, m_ce) = if is_row {
            (cs.margin.left, cs.margin.right, cs.margin.top, cs.margin.bottom)
        } else {
            (cs.margin.top, cs.margin.bottom, cs.margin.left, cs.margin.right)
        };
        let (len_main, len_cross, len_min_main, len_max_main, len_min_cross, len_max_cross) = if is_row {
            (cs.width, cs.height, cs.min_width, cs.max_width, cs.min_height, cs.max_height)
        } else {
            (cs.height, cs.width, cs.min_height, cs.max_height, cs.min_width, cs.max_width)
        };

        let c_style_main = len_main.resolve(inner_main_opt);
        let c_style_cross = len_cross.resolve(inner_cross_opt);
        let c_min_main_opt = len_min_main.resolve(inner_main_opt);
        let c_max_main = len_max_main.resolve(inner_main_opt);
        let c_min_cross = len_min_cross.resolve(inner_cross_opt);
        let c_max_cross = len_max_cross.resolve(inner_cross_opt);
        let eff_align = cs.align_self.unwrap_or(style.align_items);

        let stretch_known_cross = if style.flex_wrap == FlexWrap::NoWrap
            && eff_align == Align::Stretch
            && c_style_cross.is_none()
        {
            inner_cross_opt.map(|ic| clamp_opt((ic - (m_cs + m_ce)).max(0.0), c_min_cross, c_max_cross))
        } else {
            c_style_cross.map(|c| clamp_opt(c, c_min_cross, c_max_cross))
        };

        let mut basis_opt = c_style_main;
        if basis_opt.is_none() {
            if let (Some(ar), Some(kc)) = (cs.aspect_ratio, stretch_known_cross) {
                if ar > 0.0 {
                    basis_opt = Some(if is_row { kc * ar } else { kc / ar });
                }
            }
        }

        let c_avail_main_for_basis = if style.flex_wrap == FlexWrap::Wrap {
            child_avail_main.maybe_sub(m_ms + m_me)
        } else {
            Avail::MaxContent
        };
        let c_avail_cross_for_basis = child_avail_cross.maybe_sub(m_cs + m_ce);
        let c_has_kids = !tree.children[c_id.0 as usize].is_empty();

        let flex_basis = match basis_opt {
            Some(b) => b,
            None => {
                let (kw, kh, aw, ah) = if is_row {
                    (None, stretch_known_cross, c_avail_main_for_basis, c_avail_cross_for_basis)
                } else {
                    (stretch_known_cross, None, c_avail_cross_for_basis, c_avail_main_for_basis)
                };
                if !c_has_kids {
                    let c_pad_w = cs.padding.horiz();
                    let c_pad_h = cs.padding.vert();
                    let m_sz = measure(
                        c_id,
                        kw.map(|w| (w - c_pad_w).max(0.0)),
                        kh.map(|h| (h - c_pad_h).max(0.0)),
                        aw.maybe_sub(c_pad_w),
                        ah.maybe_sub(c_pad_h),
                    );
                    if is_row { m_sz.w + c_pad_w } else { m_sz.h + c_pad_h }
                } else {
                    let sz = solve_node(
                        tree,
                        c_id,
                        kw,
                        kh,
                        aw,
                        ah,
                        RunMode::MeasureOnly,
                        SizeProbe::Normal,
                        measure,
                    );
                    if is_row { sz.w } else { sz.h }
                }
            }
        };

        let (resolved_min_main, needs_auto_min) = match c_min_main_opt {
            Some(m) => (m, false),
            None if cs.overflow == Overflow::Hidden || cs.flex_shrink <= 0.0 => (0.0, false),
            None => (0.0, true),
        };

        let hypothetical_main = clamp_opt(flex_basis, Some(resolved_min_main), c_max_main).max(0.0);

        tree.scratch.flex_items.push(FlexItem {
            id: c_id,
            style: cs,
            margin_main_start: m_ms,
            margin_main_end: m_me,
            margin_cross_start: m_cs,
            margin_cross_end: m_ce,
            style_main: c_style_main,
            style_cross: c_style_cross,
            min_main: resolved_min_main,
            max_main: c_max_main,
            min_cross: c_min_cross,
            max_cross: c_max_cross,
            flex_basis,
            hypothetical_main,
            target_main: hypothetical_main,
            target_cross: 0.0,
            frozen: false,
            needs_auto_min,
            stretch_known_cross,
            eff_align,
        });
    }

    let items_len = tree.scratch.flex_items.len() - items_base;

    // Break into flex lines
    if items_len > 0 {
        if style.flex_wrap == FlexWrap::Wrap {
            if let Avail::Definite(line_limit) = child_avail_main {
                let mut start = 0usize;
                let mut cur_w = 0.0f32;
                for i in 0..items_len {
                    let it = &tree.scratch.flex_items[items_base + i];
                    let outer_m = it.hypothetical_main + it.margin_main();
                    if i > start && cur_w + gap_main + outer_m > line_limit + 0.001 {
                        tree.scratch.lines.push(start..i);
                        start = i;
                        cur_w = outer_m;
                    } else {
                        if i > start {
                            cur_w += gap_main;
                        }
                        cur_w += outer_m;
                    }
                }
                tree.scratch.lines.push(start..items_len);
            } else {
                tree.scratch.lines.push(0..items_len);
            }
        } else {
            tree.scratch.lines.push(0..items_len);
        }
    }

    let lines_len = tree.scratch.lines.len() - lines_base;

    // Resolve flexible lengths per line (CSS Flexbox §9.7)
    let mut max_line_main = 0.0f32;
    for li in 0..lines_len {
        let line_range = tree.scratch.lines[lines_base + li].clone();
        let line = &mut tree.scratch.flex_items[items_base + line_range.start..items_base + line_range.end];
        let gaps = if line.len() > 1 {
            gap_main * (line.len() - 1) as f32
        } else {
            0.0
        };
        let sum_hypo: f32 = line.iter().map(|it| it.hypothetical_main + it.margin_main()).sum();
        let line_content_main = sum_hypo + gaps;

        let line_target_main = match inner_main_opt {
            Some(im) => im,
            None => match child_avail_main {
                Avail::Definite(am) if style.flex_wrap == FlexWrap::NoWrap && line_content_main > am => {
                    clamp_opt(line_content_main, min_main.map(|m| (m - pad_main).max(0.0)), max_main.map(|m| (m - pad_main).max(0.0))).min(am.max(min_main.map_or(0.0, |m| (m - pad_main).max(0.0))))
                }
                _ => {
                    let min_inner = min_main.map(|m| (m - pad_main).max(0.0));
                    let max_inner = max_main.map(|m| (m - pad_main).max(0.0));
                    clamp_opt(line_content_main, min_inner, max_inner)
                }
            },
        };

        let initial_free = line_target_main - line_content_main;
        let growing = initial_free >= 0.0;

        // Compute CSS Flexbox §4.5 automatic minimum size lazily ONLY when shrinking.
        if !growing {
            for ii in line_range.start..line_range.end {
                let it = tree.scratch.flex_items[items_base + ii];
                if !it.needs_auto_min {
                    continue;
                }
                let c_id = it.id;
                let cs = it.style;
                let c_has_kids = !tree.children[c_id.0 as usize].is_empty();
                let c_pad_main = if is_row { cs.padding.horiz() } else { cs.padding.vert() };
                let c_avail_cross_for_basis = child_avail_cross.maybe_sub(it.margin_cross());
                let content_min = if !c_has_kids {
                    let c_pad_w = cs.padding.horiz();
                    let c_pad_h = cs.padding.vert();
                    let (kw, kh, aw, ah) = if is_row {
                        (None, it.stretch_known_cross, Avail::MinContent, c_avail_cross_for_basis)
                    } else {
                        (it.stretch_known_cross, None, c_avail_cross_for_basis, Avail::MinContent)
                    };
                    let m_sz = measure(
                        c_id,
                        kw.map(|w| (w - c_pad_w).max(0.0)),
                        kh.map(|h| (h - c_pad_h).max(0.0)),
                        aw.maybe_sub(c_pad_w),
                        ah.maybe_sub(c_pad_h),
                    );
                    if is_row { m_sz.w + c_pad_w } else { m_sz.h + c_pad_h }
                } else {
                    let probe = if it.style_main.is_some() {
                        if is_row { SizeProbe::IgnoreWidth } else { SizeProbe::IgnoreHeight }
                    } else {
                        SizeProbe::Normal
                    };
                    let (kw, kh, aw, ah) = if is_row {
                        (None, it.stretch_known_cross, Avail::MinContent, c_avail_cross_for_basis)
                    } else {
                        (it.stretch_known_cross, None, c_avail_cross_for_basis, Avail::MinContent)
                    };
                    let min_sz = solve_node(tree, c_id, kw, kh, aw, ah, RunMode::MeasureOnly, probe, measure);
                    (if is_row { min_sz.w } else { min_sz.h }).max(c_pad_main)
                };
                let specified_cap = it.style_main.unwrap_or(f32::INFINITY);
                let capped = content_min.min(specified_cap);
                let resolved_min = match it.max_main {
                    Some(mx) => capped.min(mx),
                    None => capped,
                };
                let it_mut = &mut tree.scratch.flex_items[items_base + ii];
                it_mut.min_main = resolved_min;
                it_mut.hypothetical_main = clamp_opt(it_mut.flex_basis, Some(resolved_min), it_mut.max_main).max(0.0);
            }
        }

        let line = &mut tree.scratch.flex_items[items_base + line_range.start..items_base + line_range.end];
        let sum_hypo: f32 = line.iter().map(|it| it.hypothetical_main + it.margin_main()).sum();
        let line_content_main = sum_hypo + gaps;
        let initial_free = line_target_main - line_content_main;
        let growing = initial_free >= 0.0;

        for it in line.iter_mut() {
            it.target_main = it.hypothetical_main;
            let no_flex = if growing {
                it.style.flex_grow <= 0.0 || it.flex_basis > it.hypothetical_main
            } else {
                it.style.flex_shrink <= 0.0 || it.flex_basis < it.hypothetical_main
            };
            it.frozen = no_flex;
        }

        loop {
            let mut unfrozen_count = 0usize;
            let mut sum_factors = 0.0f32;
            let mut sum_grow = 0.0f32;
            let mut sum_scaled_shrink = 0.0f32;
            let mut used_main = gaps;

            for it in line.iter() {
                if it.frozen {
                    used_main += it.target_main + it.margin_main();
                } else {
                    unfrozen_count += 1;
                    used_main += it.flex_basis + it.margin_main();
                    if growing {
                        sum_factors += it.style.flex_grow;
                        sum_grow += it.style.flex_grow;
                    } else {
                        sum_factors += it.style.flex_shrink;
                        sum_scaled_shrink += it.style.flex_shrink * it.flex_basis;
                    }
                }
            }

            if unfrozen_count == 0 {
                break;
            }

            let mut remaining = line_target_main - used_main;
            if sum_factors < 1.0 {
                let scaled = initial_free * sum_factors;
                if scaled.abs() < remaining.abs() {
                    remaining = scaled;
                }
            }

            let mut total_violation = 0.0f32;
            let mut unclamped_vals = [0.0f32; 16];
            let mut heap_unclamped: Vec<f32> = Vec::new();
            let use_stack = line.len() <= unclamped_vals.len();
            if !use_stack {
                heap_unclamped.resize(line.len(), 0.0);
            }

            for (idx_i, it) in line.iter_mut().enumerate() {
                if it.frozen {
                    continue;
                }
                let raw = if growing {
                    if sum_grow > 0.0 {
                        it.flex_basis + remaining * (it.style.flex_grow / sum_grow)
                    } else {
                        it.flex_basis
                    }
                } else if sum_scaled_shrink > 0.0 {
                    it.flex_basis + remaining * ((it.style.flex_shrink * it.flex_basis) / sum_scaled_shrink)
                } else {
                    it.flex_basis
                };
                let clamped = clamp_opt(raw, Some(it.min_main), it.max_main).max(0.0);
                total_violation += clamped - raw;
                it.target_main = clamped;
                if use_stack {
                    unclamped_vals[idx_i] = raw;
                } else {
                    heap_unclamped[idx_i] = raw;
                }
            }

            if total_violation.abs() < 1e-4 {
                for it in line.iter_mut() {
                    it.frozen = true;
                }
                break;
            } else if total_violation > 0.0 {
                for (idx_i, it) in line.iter_mut().enumerate() {
                    if !it.frozen {
                        let raw = if use_stack { unclamped_vals[idx_i] } else { heap_unclamped[idx_i] };
                        if it.target_main > raw {
                            it.frozen = true;
                        }
                    }
                }
            } else {
                for (idx_i, it) in line.iter_mut().enumerate() {
                    if !it.frozen {
                        let raw = if use_stack { unclamped_vals[idx_i] } else { heap_unclamped[idx_i] };
                        if it.target_main < raw {
                            it.frozen = true;
                        }
                    }
                }
            }
        }

        let actual_main: f32 = line.iter().map(|it| it.target_main + it.margin_main()).sum::<f32>() + gaps;
        max_line_main = max_line_main.max(actual_main);
    }

    // Compute cross sizes for each item and each line
    let single_line_definite_cross = if lines_len <= 1 && style.flex_wrap == FlexWrap::NoWrap {
        inner_cross_opt
    } else {
        None
    };

    for li in 0..lines_len {
        let line_range = tree.scratch.lines[lines_base + li].clone();
        let mut max_item_cross = 0.0f32;
        for ii in line_range.start..line_range.end {
            let it = tree.scratch.flex_items[items_base + ii];
            let stretch_override = if it.eff_align == Align::Stretch && it.style_cross.is_none() {
                single_line_definite_cross.map(|dc| {
                    clamp_opt((dc - it.margin_cross()).max(0.0), it.min_cross, it.max_cross)
                })
            } else {
                None
            };

            let known_c = stretch_override.or_else(|| {
                it.style_cross
                    .map(|c| clamp_opt(c, it.min_cross, it.max_cross))
                    .or_else(|| {
                        it.style.aspect_ratio.and_then(|ar| {
                            if ar > 0.0 {
                                Some(clamp_opt(
                                    if is_row { it.target_main / ar } else { it.target_main * ar },
                                    it.min_cross,
                                    it.max_cross,
                                ))
                            } else {
                                None
                            }
                        })
                    })
            });

            let resolved_c = match known_c {
                Some(c) => c,
                None => {
                    let (kw, kh, aw, ah) = if is_row {
                        (
                            Some(it.target_main),
                            None,
                            Avail::Definite(it.target_main),
                            child_avail_cross.maybe_sub(it.margin_cross()),
                        )
                    } else {
                        (
                            None,
                            Some(it.target_main),
                            child_avail_cross.maybe_sub(it.margin_cross()),
                            Avail::Definite(it.target_main),
                        )
                    };
                    let sz = solve_node(tree, it.id, kw, kh, aw, ah, RunMode::MeasureOnly, SizeProbe::Normal, measure);
                    let raw_c = if is_row { sz.h } else { sz.w };
                    clamp_opt(raw_c, it.min_cross, it.max_cross)
                }
            };
            tree.scratch.flex_items[items_base + ii].target_cross = resolved_c;
            max_item_cross = max_item_cross.max(resolved_c + it.margin_cross());
        }
        let line_c = match single_line_definite_cross {
            Some(dc) => dc,
            None => max_item_cross,
        };
        tree.scratch.floats.push(line_c);
    }

    let total_lines_cross: f32 = if lines_len == 0 {
        0.0
    } else {
        tree.scratch.floats[cross_base..cross_base + lines_len].iter().sum::<f32>()
            + gap_cross * (lines_len - 1) as f32
    };

    let final_outer_main = outer_main_opt.unwrap_or_else(|| {
        clamp_opt(max_line_main + pad_main, min_main, max_main).max(pad_main)
    });
    let final_outer_cross = outer_cross_opt.unwrap_or_else(|| {
        clamp_opt(total_lines_cross + pad_cross, min_cross, max_cross).max(pad_cross)
    });

    let final_size = if is_row {
        Size {
            w: final_outer_main,
            h: final_outer_cross,
        }
    } else {
        Size {
            w: final_outer_cross,
            h: final_outer_main,
        }
    };

    if mode == RunMode::MeasureOnly {
        tree.scratch.flex_items.truncate(items_base);
        tree.scratch.node_ids.truncate(abs_base);
        tree.scratch.lines.truncate(lines_base);
        tree.scratch.floats.truncate(cross_base);
        return final_size;
    }

    let final_inner_main = (final_outer_main - pad_main).max(0.0);
    let final_inner_cross = (final_outer_cross - pad_cross).max(0.0);
    if lines_len == 1 && style.flex_wrap == FlexWrap::NoWrap {
        tree.scratch.floats[cross_base] = final_inner_cross;
    }

    let mut cross_cursor = pad_cross_start;
    for li in 0..lines_len {
        let line_c = tree.scratch.floats[cross_base + li];
        let line_range = tree.scratch.lines[lines_base + li].clone();
        let line_len = line_range.end - line_range.start;

        let mut used_main = if line_len > 1 {
            gap_main * (line_len - 1) as f32
        } else {
            0.0
        };
        for ii in line_range.start..line_range.end {
            let it = &mut tree.scratch.flex_items[items_base + ii];
            if it.eff_align == Align::Stretch && it.style_cross.is_none() {
                it.target_cross = clamp_opt((line_c - it.margin_cross()).max(0.0), it.min_cross, it.max_cross);
            }
            used_main += it.target_main + it.margin_main();
        }
        let free_main = (final_inner_main - used_main).max(0.0);

        let (mut main_cursor, between_extra) = match style.justify_content {
            Justify::Start => (pad_main_start, 0.0),
            Justify::Center => (pad_main_start + free_main * 0.5, 0.0),
            Justify::End => (pad_main_start + free_main, 0.0),
            Justify::SpaceBetween => {
                if line_len > 1 {
                    (pad_main_start, free_main / (line_len - 1) as f32)
                } else {
                    (pad_main_start, 0.0)
                }
            }
        };

        for (pos_in_line, ii) in (line_range.start..line_range.end).enumerate() {
            let it = tree.scratch.flex_items[items_base + ii];
            let main_pos = main_cursor + it.margin_main_start;
            let free_c = (line_c - (it.target_cross + it.margin_cross())).max(0.0);
            let cross_pos = cross_cursor
                + it.margin_cross_start
                + match it.eff_align {
                    Align::Start | Align::Stretch => 0.0,
                    Align::Center => free_c * 0.5,
                    Align::End => free_c,
                };

            let (cx, cy, cw, ch) = if is_row {
                (main_pos, cross_pos, it.target_main, it.target_cross)
            } else {
                (cross_pos, main_pos, it.target_cross, it.target_main)
            };

            let actual = solve_node(
                tree,
                it.id,
                Some(cw),
                Some(ch),
                Avail::Definite(cw),
                Avail::Definite(ch),
                RunMode::PerformLayout,
                SizeProbe::Normal,
                measure,
            );
            tree.local_rects[it.id.0 as usize] = LayoutRect {
                x: cx,
                y: cy,
                w: actual.w,
                h: actual.h,
            };

            main_cursor += it.target_main + it.margin_main();
            if pos_in_line + 1 < line_len {
                main_cursor += gap_main + between_extra;
            }
        }

        cross_cursor += line_c + gap_cross;
    }

    let abs_len = tree.scratch.node_ids.len() - abs_base;
    for ai in 0..abs_len {
        let c_id = tree.scratch.node_ids[abs_base + ai];
        place_single_absolute_child(tree, c_id, style, final_size, measure);
    }

    tree.scratch.flex_items.truncate(items_base);
    tree.scratch.node_ids.truncate(abs_base);
    tree.scratch.lines.truncate(lines_base);
    tree.scratch.floats.truncate(cross_base);
    final_size
}

#[allow(clippy::too_many_arguments)]
fn solve_grid<F>(
    tree: &mut LayoutTree,
    id: NodeId,
    style: &LayoutStyle,
    known_w: Option<f32>,
    known_h: Option<f32>,
    avail_w: Avail,
    avail_h: Avail,
    mode: RunMode,
    measure: &mut F,
) -> Size
where
    F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
{
    let cols = style.grid_cols.max(1) as usize;
    let col_gap = style.resolved_col_gap();
    let row_gap = style.resolved_row_gap();
    let pad = style.padding;
    let pad_w = pad.horiz();
    let pad_h = pad.vert();

    let parent_w = avail_w.into_option();
    let parent_h = avail_h.into_option();
    let min_w = style.min_width.resolve(parent_w);
    let max_w = style.max_width.resolve(parent_w);
    let min_h = style.min_height.resolve(parent_h);
    let max_h = style.max_height.resolve(parent_h);

    let (mut w_opt, mut h_opt) = resolve_axis_pair(
        known_w,
        known_h,
        style.width.resolve(parent_w),
        style.height.resolve(parent_h),
        style.aspect_ratio,
    );
    w_opt = w_opt.map(|w| clamp_opt(w, min_w, max_w).max(pad_w));
    h_opt = h_opt.map(|h| clamp_opt(h, min_h, max_h).max(pad_h));

    let child_count = tree.children[id.0 as usize].len();
    let ids_base = tree.scratch.node_ids.len();
    for ci in 0..child_count {
        let c_id = tree.children[id.0 as usize][ci];
        if tree.styles[c_id.0 as usize].position != Position::Absolute {
            tree.scratch.node_ids.push(c_id);
        }
    }
    let in_flow_len = tree.scratch.node_ids.len() - ids_base;
    for ci in 0..child_count {
        let c_id = tree.children[id.0 as usize][ci];
        if tree.styles[c_id.0 as usize].position == Position::Absolute {
            tree.scratch.node_ids.push(c_id);
        }
    }
    let abs_base = ids_base + in_flow_len;
    let abs_len = tree.scratch.node_ids.len() - abs_base;

    let total_col_gaps = col_gap * (cols.saturating_sub(1)) as f32;
    let col_w = match w_opt {
        Some(w) => ((w - pad_w - total_col_gaps) / cols as f32).max(0.0),
        None => {
            let mut max_cw = 0.0f32;
            let cell_avail_w = avail_w.maybe_sub(pad_w);
            let cell_avail_h = h_opt
                .map(|h| Avail::Definite((h - pad_h).max(0.0)))
                .unwrap_or_else(|| avail_h.maybe_sub(pad_h));
            for i in 0..in_flow_len {
                let c_id = tree.scratch.node_ids[ids_base + i];
                let cs = tree.styles[c_id.0 as usize];
                let cw = match cs.width.resolve(None) {
                    Some(v) => v,
                    None => solve_node(tree, c_id, None, None, cell_avail_w, cell_avail_h, RunMode::MeasureOnly, SizeProbe::Normal, measure).w,
                };
                max_cw = max_cw.max(cw + cs.margin.horiz());
            }
            max_cw
        }
    };

    let row_count = in_flow_len.div_ceil(cols);
    let rh_base = tree.scratch.floats.len();
    let mut total_rows_h = 0.0f32;

    for row_idx in 0..row_count {
        let start = row_idx * cols;
        let end = (start + cols).min(in_flow_len);
        let mut rh = 0.0f32;
        for i in start..end {
            let c_id = tree.scratch.node_ids[ids_base + i];
            let cs = tree.styles[c_id.0 as usize];
            let eff_align_x = cs.align_self.unwrap_or(style.align_items);
            let cw_inner = (col_w - cs.margin.horiz()).max(0.0);
            let cw_known = if let Some(sw) = cs.width.resolve(Some(cw_inner)) {
                Some(clamp_opt(sw, cs.min_width.resolve(Some(cw_inner)), cs.max_width.resolve(Some(cw_inner))))
            } else if eff_align_x == Align::Stretch {
                Some(clamp_opt(cw_inner, cs.min_width.resolve(Some(cw_inner)), cs.max_width.resolve(Some(cw_inner))))
            } else {
                None
            };
            let ch_known = cs.height.resolve(h_opt.map(|h| (h - pad_h).max(0.0))).map(|h| {
                clamp_opt(h, cs.min_height.resolve(None), cs.max_height.resolve(None))
            });
            let sz = if let Some(ch) = ch_known {
                Size { w: cw_known.unwrap_or(cw_inner), h: ch }
            } else {
                solve_node(
                    tree,
                    c_id,
                    cw_known,
                    None,
                    Avail::Definite(cw_inner),
                    Avail::MaxContent,
                    RunMode::MeasureOnly,
                    SizeProbe::Normal,
                    measure,
                )
            };
            rh = rh.max(sz.h + cs.margin.vert());
        }
        tree.scratch.floats.push(rh);
        total_rows_h += rh;
    }
    if row_count > 1 {
        total_rows_h += row_gap * (row_count - 1) as f32;
    }

    let final_w = w_opt.unwrap_or_else(|| {
        clamp_opt(pad_w + col_w * cols as f32 + total_col_gaps, min_w, max_w).max(pad_w)
    });
    let final_h = h_opt.unwrap_or_else(|| {
        clamp_opt(pad_h + total_rows_h, min_h, max_h).max(pad_h)
    });
    let final_size = Size { w: final_w, h: final_h };

    if mode == RunMode::MeasureOnly {
        tree.scratch.node_ids.truncate(ids_base);
        tree.scratch.floats.truncate(rh_base);
        return final_size;
    }

    let mut y_cursor = pad.top;
    for row_idx in 0..row_count {
        let rh = tree.scratch.floats[rh_base + row_idx];
        let start = row_idx * cols;
        let end = (start + cols).min(in_flow_len);
        for (col_idx, i) in (start..end).enumerate() {
            let c_id = tree.scratch.node_ids[ids_base + i];
            let cs = tree.styles[c_id.0 as usize];
            let eff_align = cs.align_self.unwrap_or(style.align_items);
            let cell_avail_w = (col_w - cs.margin.horiz()).max(0.0);
            let cell_avail_h = (rh - cs.margin.vert()).max(0.0);

            let target_w = cs
                .width
                .resolve(Some(cell_avail_w))
                .map(|v| clamp_opt(v, cs.min_width.resolve(Some(cell_avail_w)), cs.max_width.resolve(Some(cell_avail_w))))
                .unwrap_or_else(|| {
                    if eff_align == Align::Stretch {
                        clamp_opt(cell_avail_w, cs.min_width.resolve(Some(cell_avail_w)), cs.max_width.resolve(Some(cell_avail_w)))
                    } else {
                        solve_node(
                            tree,
                            c_id,
                            None,
                            None,
                            Avail::Definite(cell_avail_w),
                            Avail::Definite(cell_avail_h),
                            RunMode::MeasureOnly,
                            SizeProbe::Normal,
                            measure,
                        )
                        .w
                    }
                });

            let target_h = cs
                .height
                .resolve(Some(cell_avail_h))
                .map(|v| clamp_opt(v, cs.min_height.resolve(Some(cell_avail_h)), cs.max_height.resolve(Some(cell_avail_h))))
                .unwrap_or_else(|| {
                    if eff_align == Align::Stretch {
                        clamp_opt(cell_avail_h, cs.min_height.resolve(Some(cell_avail_h)), cs.max_height.resolve(Some(cell_avail_h)))
                    } else {
                        solve_node(
                            tree,
                            c_id,
                            Some(target_w),
                            None,
                            Avail::Definite(target_w),
                            Avail::Definite(cell_avail_h),
                            RunMode::MeasureOnly,
                            SizeProbe::Normal,
                            measure,
                        )
                        .h
                    }
                });

            let actual = solve_node(
                tree,
                c_id,
                Some(target_w),
                Some(target_h),
                Avail::Definite(target_w),
                Avail::Definite(target_h),
                RunMode::PerformLayout,
                SizeProbe::Normal,
                measure,
            );
            let cx = pad.left + col_idx as f32 * (col_w + col_gap) + cs.margin.left;
            let free_y = (cell_avail_h - actual.h).max(0.0);
            let cy = y_cursor
                + cs.margin.top
                + match eff_align {
                    Align::Start | Align::Stretch => 0.0,
                    Align::Center => free_y * 0.5,
                    Align::End => free_y,
                };
            tree.local_rects[c_id.0 as usize] = LayoutRect {
                x: cx,
                y: cy,
                w: actual.w,
                h: actual.h,
            };
        }
        y_cursor += rh + row_gap;
    }

    for ai in 0..abs_len {
        let c_id = tree.scratch.node_ids[abs_base + ai];
        place_single_absolute_child(tree, c_id, style, final_size, measure);
    }

    tree.scratch.node_ids.truncate(ids_base);
    tree.scratch.floats.truncate(rh_base);
    final_size
}

fn place_single_absolute_child<F>(
    tree: &mut LayoutTree,
    c_id: NodeId,
    parent_style: &LayoutStyle,
    parent_size: Size,
    measure: &mut F,
) where
    F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
{
    let pw = parent_size.w;
    let ph = parent_size.h;
    let pad = parent_style.padding;
    let inner_w = (pw - pad.horiz()).max(0.0);
    let inner_h = (ph - pad.vert()).max(0.0);
    let is_row = matches!(parent_style.direction, FlexDir::Row);

    let cs = tree.styles[c_id.0 as usize];
    let min_w = cs.min_width.resolve(Some(pw));
    let max_w = cs.max_width.resolve(Some(pw));
    let min_h = cs.min_height.resolve(Some(ph));
    let max_h = cs.max_height.resolve(Some(ph));

    let mut known_w = cs.width.resolve(Some(pw));
    if known_w.is_none() {
        if let (Some(l), Some(r)) = (cs.inset_left, cs.inset_right) {
            known_w = Some((pw - l - r - cs.margin.horiz()).max(0.0));
        }
    }
    known_w = known_w.map(|w| clamp_opt(w, min_w, max_w));

    let mut known_h = cs.height.resolve(Some(ph));
    if known_h.is_none() {
        if let (Some(t), Some(b)) = (cs.inset_top, cs.inset_bottom) {
            known_h = Some((ph - t - b - cs.margin.vert()).max(0.0));
        }
    }
    known_h = known_h.map(|h| clamp_opt(h, min_h, max_h));

    let (kw, kh) = resolve_axis_pair(known_w, known_h, None, None, cs.aspect_ratio);
    let actual = solve_node(
        tree,
        c_id,
        kw,
        kh,
        Avail::Definite((pw - cs.margin.horiz()).max(0.0)),
        Avail::Definite((ph - cs.margin.vert()).max(0.0)),
        RunMode::PerformLayout,
        SizeProbe::Normal,
        measure,
    );

    let x = if let Some(l) = cs.inset_left {
        l + cs.margin.left
    } else if let Some(r) = cs.inset_right {
        pw - r - actual.w - cs.margin.right
    } else {
        let align_x = if is_row {
            match parent_style.justify_content {
                Justify::Start | Justify::SpaceBetween => Align::Start,
                Justify::Center => Align::Center,
                Justify::End => Align::End,
            }
        } else {
            cs.align_self.unwrap_or(parent_style.align_items)
        };
        let free_x = (inner_w - actual.w - cs.margin.horiz()).max(0.0);
        pad.left
            + cs.margin.left
            + match align_x {
                Align::Start | Align::Stretch => 0.0,
                Align::Center => free_x * 0.5,
                Align::End => free_x,
            }
    };

    let y = if let Some(t) = cs.inset_top {
        t + cs.margin.top
    } else if let Some(b) = cs.inset_bottom {
        ph - b - actual.h - cs.margin.bottom
    } else {
        let align_y = if is_row {
            cs.align_self.unwrap_or(parent_style.align_items)
        } else {
            match parent_style.justify_content {
                Justify::Start | Justify::SpaceBetween => Align::Start,
                Justify::Center => Align::Center,
                Justify::End => Align::End,
            }
        };
        let free_y = (inner_h - actual.h - cs.margin.vert()).max(0.0);
        pad.top
            + cs.margin.top
            + match align_y {
                Align::Start | Align::Stretch => 0.0,
                Align::Center => free_y * 0.5,
                Align::End => free_y,
            }
    };

    tree.local_rects[c_id.0 as usize] = LayoutRect {
        x,
        y,
        w: actual.w,
        h: actual.h,
    };
}

pub(crate) fn round_layout_subtree(tree: &mut LayoutTree, id: NodeId, cum_x: f32, cum_y: f32) {
    let idx = id.0 as usize;
    if tree.dirty[idx] == dirty_flags::CLEAN {
        return;
    }
    tree.dirty[idx] = dirty_flags::CLEAN;
    let raw = tree.local_rects[idx];
    let abs_x = cum_x + raw.x;
    let abs_y = cum_y + raw.y;
    let rx = raw.x.round();
    let ry = raw.y.round();
    let rw = (abs_x + raw.w).round() - abs_x.round();
    let rh = (abs_y + raw.h).round() - abs_y.round();
    tree.local_rects[idx] = LayoutRect {
        x: rx,
        y: ry,
        w: rw.max(0.0),
        h: rh.max(0.0),
    };
    let count = tree.children[idx].len();
    for i in 0..count {
        let c_id = tree.children[idx][i];
        round_layout_subtree(tree, c_id, abs_x, abs_y);
    }
}
