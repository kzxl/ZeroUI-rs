use crate::widgets::buttons::z_button_ghost;
use crate::widgets::data::SortDirection;
use crate::widgets::feedback::{z_empty_state, z_status_pill, StatusTone};
use crate::widgets::icons::{z_icon, ZIcon};
use zero_ui_core::{
    box_el, col, row, spacer, text, ActionId, Color, CursorKind, Element, Rect, TextAlign, ZTheme,
};

pub const DEFAULT_VIRTUAL_VSCROLL_W: f32 = 10.0;
pub const DEFAULT_MIN_COL_W: f32 = 52.0;
pub const DEFAULT_MAX_COL_W: f32 = 520.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualCellDisplay {
    Loaded { text: String, is_null: bool },
    Loading,
}

#[derive(Debug, Clone)]
pub struct VirtualGridColumn {
    pub title: String,
    pub width: Option<f32>,
    pub mono: bool,
    pub align: TextAlign,
    pub is_numeric: bool,
}

pub trait VirtualTableDataSource {
    fn columns(&self) -> Vec<VirtualGridColumn>;
    fn total_rows(&self) -> u64;
    fn cell_display(&self, row: u64, col: usize, max_chars: usize) -> VirtualCellDisplay;
    fn mode_badge(&self) -> Option<&str> {
        None
    }
}

#[derive(Debug, Clone, Copy)]
pub struct VirtualGridActions {
    pub sort_col: fn(usize) -> ActionId,
    pub resize_col: fn(usize) -> ActionId,
    pub select_row: fn(usize) -> ActionId,
    pub select_cell: fn(usize, usize) -> ActionId,
    pub vscroll_track: ActionId,
    pub hscroll_track: ActionId,
    pub hscroll_left: ActionId,
    pub hscroll_right: ActionId,
    pub stop_streaming: Option<ActionId>,
    pub clear_filter: Option<ActionId>,
}

#[derive(Debug, Clone, Copy)]
pub struct VirtualGridViewState<'a> {
    pub scroll_row: u64,
    pub scroll_col: usize,
    pub visible_rows: usize,
    pub row_height: f32,
    pub viewport_width: f32,
    pub col_widths: &'a [f32],
    pub visible_total: u64,
    pub is_filtered: bool,
    pub streaming: bool,
    pub busy_label: Option<&'a str>,
    pub sort_col: Option<(usize, SortDirection)>,
    pub selected_row: Option<u64>,
    pub selected_cell: Option<(u64, usize)>,
    pub clear_filter_label: &'a str,
}

/// Formats an unsigned 64-bit integer with comma thousand separators (e.g. `10,000,000`).
pub fn format_u64_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

/// Computes row-number gutter width scaled for up to 1B+ row indices.
pub fn virtual_gutter_width(visible_total: u64) -> f32 {
    if visible_total >= 100_000_000 {
        98.0
    } else if visible_total >= 10_000_000 {
        86.0
    } else if visible_total >= 1_000_000 {
        72.0
    } else if visible_total >= 10_000 {
        60.0
    } else {
        50.0
    }
}

/// Converts a vertical scrollbar pointer coordinate into a `u64` row offset using `f64` precision.
/// Avoids IEEE-754 `f32` mantissa quantization when virtual logical height exceeds `16.7M px`.
pub fn virtual_scroll_row_from_pointer(
    y: f32,
    track_rect: Rect,
    visible_rows: usize,
    total_rows: u64,
    min_thumb_px: f64,
) -> u64 {
    let max_scroll = total_rows.saturating_sub(visible_rows as u64);
    if max_scroll == 0 || track_rect.h <= 1.0 {
        return 0;
    }
    let track_h = track_rect.h as f64;
    let thumb_h = ((visible_rows as f64 / total_rows.max(1) as f64) * track_h)
        .clamp(min_thumb_px.max(8.0), track_h);
    let ratio = if track_h <= thumb_h + 0.5 {
        (((y - track_rect.y) as f64) / track_h).clamp(0.0, 1.0)
    } else {
        let scrollable = (track_h - thumb_h).max(1.0);
        ((((y - track_rect.y) as f64) - thumb_h * 0.5) / scrollable).clamp(0.0, 1.0)
    };
    (ratio * max_scroll as f64).round() as u64
}

/// Computes `[start_col, end_col)` fitting cleanly within `viewport_width`.
pub fn virtual_visible_col_range(
    col_widths: &[f32],
    scroll_col: usize,
    viewport_width: f32,
    gutter_width: f32,
    vscroll_width: f32,
    has_vscroll: bool,
) -> (usize, usize) {
    let total = col_widths.len();
    if total == 0 {
        return (0, 0);
    }
    let start = scroll_col.min(total - 1);
    let avail = (viewport_width
        - gutter_width
        - if has_vscroll { vscroll_width } else { 0.0 })
    .max(60.0);

    let mut used = 0.0f32;
    let mut end = start;
    while end < total {
        let w = col_widths.get(end).copied().unwrap_or(120.0);
        if end > start && used + w > avail {
            break;
        }
        used += w;
        end += 1;
    }
    (start, end.max(start + 1))
}

/// Vertical scrollbar track for `>10M`-row grids using `f64` positioning.
pub fn z_virtual_vscroll(
    total_rows: u64,
    visible_rows: usize,
    row_height: f32,
    start_row: u64,
    max_start_row: u64,
    track_action: ActionId,
    theme: &ZTheme,
) -> Element {
    let vis_h = (visible_rows as f64 * row_height.max(12.0) as f64).max(64.0);
    let thumb_ratio = (visible_rows as f64 / total_rows.max(1) as f64).clamp(0.0, 1.0);
    let thumb_h = (vis_h * thumb_ratio).clamp(24.0, vis_h) as f32;
    let offset_ratio = if max_start_row > 0 {
        (start_row as f64 / max_start_row as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = ((vis_h - thumb_h as f64).max(0.0) * offset_ratio) as f32;

    let mut track = col()
        .w(DEFAULT_VIRTUAL_VSCROLL_W)
        .h_full()
        .no_shrink()
        .p(2.0)
        .bg(theme.bg_input)
        .border_left(1.0, theme.border_subtle)
        .cursor(CursorKind::Pointer)
        .on_drag(track_action)
        .on_click(track_action);
    if thumb_top > 0.5 {
        track = track.child(box_el().w(6.0).h(thumb_top));
    }
    track.child(
        box_el()
            .w(6.0)
            .h(thumb_h)
            .rounded(3.0)
            .bg(theme.border_default),
    )
}

/// Horizontal scrollbar track for wide multi-column virtual tables (`actions = (left, track, right)`).
pub fn z_virtual_hscroll(
    total_cols: usize,
    start_col: usize,
    end_col: usize,
    viewport_w: f32,
    actions: (ActionId, ActionId, ActionId),
    theme: &ZTheme,
) -> Element {
    let (left_action, track_action, right_action) = actions;
    let vis_cols = end_col.saturating_sub(start_col).max(1);
    let max_start = total_cols.saturating_sub(1).max(1);
    let track_w = (viewport_w - 38.0).max(80.0);
    let thumb_ratio = (vis_cols as f32 / total_cols.max(1) as f32).clamp(0.10, 1.0);
    let thumb_w = (track_w * thumb_ratio).max(24.0);
    let offset_ratio = (start_col as f32 / max_start as f32).clamp(0.0, 1.0);
    let thumb_left = (track_w - thumb_w).max(0.0) * offset_ratio;

    let mut track = row()
        .flex_1()
        .min_w(0.0)
        .h_full()
        .p(2.0)
        .items_center()
        .cursor(CursorKind::Pointer)
        .on_drag(track_action)
        .on_click(track_action);
    if thumb_left > 0.5 {
        track = track.child(box_el().w(thumb_left).h(6.0).no_shrink());
    }
    track = track.child(
        box_el()
            .w(thumb_w)
            .h(6.0)
            .no_shrink()
            .rounded(3.0)
            .bg(theme.border_default),
    );

    row()
        .w_full()
        .h(14.0)
        .bg(theme.bg_input)
        .border_top(1.0, theme.border_subtle)
        .items_center()
        .child(hscroll_btn(ZIcon::ChevronLeft, left_action, theme))
        .child(track)
        .child(hscroll_btn(ZIcon::ChevronRight, right_action, theme))
}

fn hscroll_btn(icon: ZIcon, action: ActionId, theme: &ZTheme) -> Element {
    box_el()
        .w(18.0)
        .h_full()
        .no_shrink()
        .items_center()
        .justify_center()
        .hover_bg(theme.bg_hover)
        .active_bg(theme.bg_active)
        .cursor(CursorKind::Pointer)
        .on_click(action)
        .child(z_icon(icon, 9.0, theme.text_muted))
}

/// Flat quiet placeholder bar for paged cells awaiting background fetch.
pub fn z_virtual_grid_skeleton_cell(row_idx: u64, col_idx: usize, theme: &ZTheme) -> Element {
    let w = match (row_idx.wrapping_add(col_idx as u64)) % 3 {
        0 => 42.0,
        1 => 56.0,
        _ => 48.0,
    };
    box_el()
        .w(w)
        .h(10.0)
        .rounded(2.0)
        .bg(theme.border_subtle)
}

#[allow(clippy::too_many_arguments)]
pub fn z_virtual_grid_footer(
    total_rows: u64,
    visible_total: u64,
    is_filtered: bool,
    start_row: u64,
    end_row: u64,
    total_cols: usize,
    start_col: usize,
    end_col: usize,
    has_hscroll: bool,
    mode_badge: Option<&str>,
    busy_label: Option<&str>,
    streaming: bool,
    stop_action: Option<ActionId>,
    theme: &ZTheme,
) -> Element {
    let total_str = format_u64_commas(total_rows);
    let vis_str = format_u64_commas(visible_total);
    let rows_label = if total_rows == 0 {
        if streaming {
            "Streaming 0 rows...".to_string()
        } else {
            "0 rows".to_string()
        }
    } else if is_filtered && visible_total == 0 {
        format!("Matched 0 of {total_str} rows")
    } else if is_filtered {
        format!(
            "Matched {vis_str} of {total_str} · {}..{}",
            format_u64_commas(start_row + 1),
            format_u64_commas(end_row)
        )
    } else {
        format!(
            "Showing rows {}..{} of {total_str}",
            format_u64_commas(start_row + 1),
            format_u64_commas(end_row)
        )
    };
    let cols_label = if has_hscroll {
        format!(
            "Ctrl+G Go to · Cols {}..{} of {total_cols} · Shift+Wheel",
            start_col + 1,
            end_col
        )
    } else {
        format!(
            "Ctrl+G Go to · Cols {}..{} of {total_cols}",
            start_col + 1,
            end_col
        )
    };

    let mut footer = row()
        .w_full()
        .h(24.0)
        .px(10.0)
        .gap(8.0)
        .bg(theme.bg_input)
        .border_top(1.0, theme.border_subtle)
        .items_center()
        .child(text(rows_label).font_size(11.0).mono().color(theme.text_muted));

    if let Some(badge) = mode_badge {
        footer = footer.child(z_status_pill(badge, StatusTone::Info, theme));
    }
    if let Some(busy) = busy_label {
        footer = footer.child(text(busy).font_size(10.5).mono().color(theme.primary_accent));
    }
    if streaming {
        if let Some(act) = stop_action {
            footer = footer.child(z_button_ghost("Stop", act, theme));
        }
    }

    footer.child(spacer()).child(
        text(cols_label)
            .font_size(11.0)
            .mono()
            .color(theme.text_secondary),
    )
}

/// High-scale `>10M`-row virtual grid widget using O(1) materialized DOM nodes and `f64` scrollbar math.
pub fn z_virtual_grid<M>(
    source: &dyn VirtualTableDataSource,
    state: &VirtualGridViewState<'_>,
    actions: &VirtualGridActions,
    map_display_to_actual: M,
    preview_bar: Option<Element>,
    theme: &ZTheme,
) -> Element
where
    M: Fn(u64) -> u64,
{
    let cols = source.columns();
    if cols.is_empty() && state.streaming {
        return crate::widgets::feedback::z_skeleton_rows(6, theme);
    }

    let total_rows = source.total_rows();
    let visible_total = state.visible_total;
    let total_cols = cols.len();
    let vis_rows = state.visible_rows;
    let max_start_row = visible_total.saturating_sub(vis_rows as u64);
    let start_row = state.scroll_row.min(max_start_row);
    let end_row = start_row.saturating_add(vis_rows as u64).min(visible_total);
    let has_vscroll = visible_total > vis_rows as u64 && vis_rows > 0;
    let gutter_w = virtual_gutter_width(visible_total);

    let widths: Vec<f32> = (0..total_cols)
        .map(|i| {
            state
                .col_widths
                .get(i)
                .copied()
                .or_else(|| cols.get(i).and_then(|c| c.width))
                .unwrap_or(120.0)
        })
        .collect();
    let (start_col, end_col) = virtual_visible_col_range(
        &widths,
        state.scroll_col,
        state.viewport_width,
        gutter_w,
        DEFAULT_VIRTUAL_VSCROLL_W,
        has_vscroll,
    );
    let has_hscroll = end_col.saturating_sub(start_col) < total_cols || state.scroll_col > 0;

    let header = render_virtual_header(
        &cols,
        gutter_w,
        state.sort_col,
        &widths,
        start_col,
        end_col,
        has_vscroll,
        actions,
        theme,
    );

    let mut body = col().flex_1().min_w(0.0).clip();
    if total_rows == 0 {
        body = body.p(12.0).child(z_empty_state(
            if state.streaming {
                "Streaming..."
            } else {
                "No records"
            },
            if state.streaming {
                "Waiting for first streamed chunk."
            } else {
                "Query returned 0 rows."
            },
            None,
            theme,
        ));
    } else if visible_total == 0 {
        let clear_action = actions
            .clear_filter
            .map(|act| (state.clear_filter_label, act));
        body = body.p(12.0).child(z_empty_state(
            "No matching rows",
            "No rows match the current filter.",
            clear_action,
            theme,
        ));
    } else {
        let null_bg = theme.warning.with_alpha(if theme.is_dark { 0.10 } else { 0.18 });
        for (vis_row, display_idx) in (start_row..end_row).enumerate() {
            let actual_idx = map_display_to_actual(display_idx);
            body = body.child(render_virtual_row(
                source,
                &cols,
                state,
                &widths,
                gutter_w,
                vis_row,
                display_idx,
                actual_idx,
                start_col,
                end_col,
                null_bg,
                actions,
                theme,
            ));
        }
    }

    let mut body_wrap = row().w_full().flex_1().min_h(0.0).clip().child(body);
    if has_vscroll {
        body_wrap = body_wrap.child(z_virtual_vscroll(
            visible_total,
            vis_rows,
            state.row_height,
            start_row,
            max_start_row,
            actions.vscroll_track,
            theme,
        ));
    }

    let mut grid = col()
        .w_full()
        .flex_1()
        .min_h(0.0)
        .rounded(8.0)
        .bg(theme.bg_card)
        .border(1.0, theme.border_default)
        .clip()
        .child(header)
        .child(body_wrap);

    if has_hscroll {
        grid = grid.child(z_virtual_hscroll(
            total_cols,
            start_col,
            end_col,
            state.viewport_width,
            (
                actions.hscroll_left,
                actions.hscroll_track,
                actions.hscroll_right,
            ),
            theme,
        ));
    }

    if let Some(preview) = preview_bar {
        grid = grid.child(preview);
    }

    grid.child(z_virtual_grid_footer(
        total_rows,
        visible_total,
        state.is_filtered,
        start_row,
        end_row,
        total_cols,
        start_col,
        end_col,
        has_hscroll,
        source.mode_badge(),
        state.busy_label,
        state.streaming,
        actions.stop_streaming,
        theme,
    ))
}

#[allow(clippy::too_many_arguments)]
fn render_virtual_header(
    cols: &[VirtualGridColumn],
    gutter_w: f32,
    sort_col: Option<(usize, SortDirection)>,
    widths: &[f32],
    start_col: usize,
    end_col: usize,
    has_vscroll: bool,
    actions: &VirtualGridActions,
    theme: &ZTheme,
) -> Element {
    let mut header = row()
        .w_full()
        .h(26.0)
        .bg(theme.bg_input)
        .border_bottom(1.0, theme.border_default)
        .items_center()
        .clip()
        .child(
            box_el()
                .w(gutter_w)
                .h_full()
                .no_shrink()
                .border_right(1.0, theme.border_default)
                .items_center()
                .justify_center()
                .child(text("#").font_size(11.0).bold().mono().color(theme.text_muted)),
        );

    for (c, col_def) in cols.iter().enumerate().take(end_col).skip(start_col) {
        let col_w = widths.get(c).copied().unwrap_or(120.0);
        let sorted = sort_col.filter(|(sc, _)| *sc == c);
        let title_el = text(&col_def.title)
            .font_size(11.5)
            .bold()
            .h(16.0)
            .truncate()
            .flex_1()
            .min_w(0.0)
            .when(col_def.is_numeric, |el| el.mono().text_right())
            .when(!col_def.is_numeric, |el| match col_def.align {
                TextAlign::Left => el.text_left(),
                TextAlign::Center => el.text_center(),
                TextAlign::Right => el.text_right(),
            })
            .color(if sorted.is_some() {
                theme.primary_accent
            } else {
                theme.text_secondary
            });

        let mut title_btn = row()
            .flex_1()
            .min_w(0.0)
            .h_full()
            .px(6.0)
            .gap(4.0)
            .items_center()
            .hover_bg(theme.bg_hover)
            .active_bg(theme.bg_active)
            .cursor(CursorKind::Pointer)
            .on_click((actions.sort_col)(c))
            .child(title_el);

        if let Some((_, dir)) = sorted {
            title_btn = title_btn.child(z_icon(
                match dir {
                    SortDirection::Asc => ZIcon::ChevronUp,
                    SortDirection::Desc => ZIcon::ChevronDown,
                },
                10.0,
                theme.primary_accent,
            ));
        }

        let resize_handle = box_el()
            .w(4.0)
            .h_full()
            .no_shrink()
            .hover_bg(theme.primary_accent.with_alpha(0.45))
            .cursor(CursorKind::EwResize)
            .on_drag((actions.resize_col)(c));

        header = header.child(
            row()
                .w(col_w)
                .h_full()
                .no_shrink()
                .clip()
                .border_right(1.0, theme.border_subtle)
                .items_center()
                .child(title_btn)
                .child(resize_handle),
        );
    }

    if has_vscroll {
        header = header.child(
            box_el()
                .w(DEFAULT_VIRTUAL_VSCROLL_W)
                .h_full()
                .no_shrink()
                .bg(theme.bg_input),
        );
    }
    header
}

#[allow(clippy::too_many_arguments)]
fn render_virtual_row(
    source: &dyn VirtualTableDataSource,
    cols: &[VirtualGridColumn],
    state: &VirtualGridViewState<'_>,
    widths: &[f32],
    gutter_w: f32,
    vis_row: usize,
    display_idx: u64,
    actual_idx: u64,
    start_col: usize,
    end_col: usize,
    null_bg: Color,
    actions: &VirtualGridActions,
    theme: &ZTheme,
) -> Element {
    let row_selected = state.selected_row == Some(actual_idx);
    let striped = display_idx % 2 == 1;
    let no_cell_selected = state.selected_cell.is_none();
    let row_bg = if row_selected && no_cell_selected {
        theme.selection_bg
    } else if striped {
        theme.bg_input
    } else {
        theme.bg_card
    };

    let gutter = row()
        .w(gutter_w)
        .h_full()
        .px(5.0)
        .no_shrink()
        .border_right(1.0, theme.border_default)
        .bg(if row_selected {
            theme.selection_bg
        } else {
            theme.bg_input
        })
        .hover_bg(theme.bg_hover)
        .cursor(CursorKind::Pointer)
        .items_center()
        .on_click((actions.select_row)(vis_row))
        .child(
            text(format_u64_commas(display_idx + 1))
                .font_size(11.0)
                .mono()
                .w_full()
                .min_w(0.0)
                .h(15.0)
                .truncate()
                .text_right()
                .color(if row_selected {
                    theme.primary_accent
                } else {
                    theme.text_muted
                }),
        );

    let mut r = row()
        .w_full()
        .h(state.row_height)
        .bg(row_bg)
        .border_bottom(1.0, theme.border_subtle)
        .items_center()
        .clip()
        .child(gutter);

    for (vis_col, c) in (start_col..end_col).enumerate() {
        let col_w = widths.get(c).copied().unwrap_or(120.0);
        let is_cell_active = state.selected_cell == Some((actual_idx, c));
        let col_def = &cols[c];
        let (is_null, content) = match source.cell_display(actual_idx, c, 140) {
            VirtualCellDisplay::Loading => (
                false,
                z_virtual_grid_skeleton_cell(actual_idx, c, theme),
            ),
            VirtualCellDisplay::Loaded {
                text: cell_text,
                is_null,
            } => {
                let is_mono = col_def.mono || looks_like_timestamp(&cell_text);
                let cell_fg = if is_cell_active {
                    theme.primary_accent
                } else if is_null {
                    if theme.is_dark {
                        theme.warning.with_alpha(0.75)
                    } else {
                        theme.text_muted
                    }
                } else {
                    theme.text_primary
                };
                let label = text(cell_text)
                    .font_size(11.5)
                    .w_full()
                    .min_w(0.0)
                    .h(16.0)
                    .truncate()
                    .when(is_mono, |el| el.mono())
                    .when(col_def.is_numeric, |el| el.text_right())
                    .when(!col_def.is_numeric, |el| match col_def.align {
                        TextAlign::Left => el.text_left(),
                        TextAlign::Center => el.text_center(),
                        TextAlign::Right => el.text_right(),
                    })
                    .color(cell_fg);
                (is_null, label)
            }
        };

        let cell_bg = if is_cell_active {
            theme.selection_bg
        } else if is_null {
            null_bg
        } else {
            Color::TRANSPARENT
        };

        let cell = row()
            .w(col_w)
            .h_full()
            .px(6.0)
            .no_shrink()
            .clip()
            .bg(cell_bg)
            .hover_bg(theme.bg_hover)
            .cursor(CursorKind::Pointer)
            .items_center()
            .on_click((actions.select_cell)(vis_row, vis_col))
            .when(is_cell_active, |el| el.border(1.0, theme.primary_accent))
            .when(!is_cell_active, |el| el.border_right(1.0, theme.border_subtle))
            .child(content);

        r = r.child(cell);
    }

    r
}

fn looks_like_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 19 && b.get(4) == Some(&b'-') && b.get(7) == Some(&b'-') && s.contains(':')
}

#[cfg(test)]
mod tests {
    use super::*;
    use zero_ui_core::{DrawList, SimpleTextMeasurer, UiTree};

    struct MockTenMillionSource {
        rows: u64,
        cols: Vec<VirtualGridColumn>,
    }

    impl VirtualTableDataSource for MockTenMillionSource {
        fn columns(&self) -> Vec<VirtualGridColumn> {
            self.cols.clone()
        }

        fn total_rows(&self) -> u64 {
            self.rows
        }

        fn cell_display(&self, row: u64, col: usize, _max_chars: usize) -> VirtualCellDisplay {
            if row >= 9_999_985 {
                return VirtualCellDisplay::Loading;
            }
            match col {
                0 => VirtualCellDisplay::Loaded {
                    text: row.to_string(),
                    is_null: false,
                },
                1 => VirtualCellDisplay::Loaded {
                    text: format!("ORD-{row}"),
                    is_null: false,
                },
                _ => VirtualCellDisplay::Loaded {
                    text: "NULL".to_string(),
                    is_null: true,
                },
            }
        }

        fn mode_badge(&self) -> Option<&str> {
            Some("DISK-SPILL")
        }
    }

    fn sort_act(c: usize) -> ActionId {
        1000 + c as u64
    }
    fn resize_act(c: usize) -> ActionId {
        2000 + c as u64
    }
    fn row_act(r: usize) -> ActionId {
        3000 + r as u64
    }
    fn cell_act(r: usize, c: usize) -> ActionId {
        10_000 + (r as u64) * 100 + c as u64
    }

    #[test]
    fn format_commas_and_gutter_scale_for_ten_million_plus() {
        assert_eq!(format_u64_commas(0), "0");
        assert_eq!(format_u64_commas(999), "999");
        assert_eq!(format_u64_commas(10_000_000), "10,000,000");
        assert_eq!(format_u64_commas(1_234_567_890), "1,234,567,890");

        assert!(virtual_gutter_width(500) <= 50.0);
        assert!(virtual_gutter_width(10_000) >= 60.0);
        assert!(virtual_gutter_width(1_000_000) >= 72.0);
        assert!(virtual_gutter_width(10_000_000) >= 86.0);
        assert!(virtual_gutter_width(1_000_000_000) >= 98.0);
    }

    #[test]
    fn f64_scroll_stays_exact_at_ten_million_and_one_billion_rows() {
        let rect = Rect::new(0.0, 0.0, 10.0, 400.0);
        assert_eq!(virtual_scroll_row_from_pointer(0.0, rect, 20, 10_000_000, 24.0), 0);
        assert_eq!(
            virtual_scroll_row_from_pointer(400.0, rect, 20, 10_000_000, 24.0),
            9_999_980
        );
        let mid_10m = virtual_scroll_row_from_pointer(200.0, rect, 20, 10_000_000, 24.0);
        assert!((mid_10m as i64 - 4_999_990).abs() < 50_000);

        let end_1b = virtual_scroll_row_from_pointer(400.0, rect, 20, 1_000_000_000, 24.0);
        assert_eq!(end_1b, 999_999_980);
    }

    #[test]
    fn z_virtual_grid_renders_10m_rows_and_skeletons_in_o1_nodes() {
        let theme = ZTheme::obsidian_dark();
        let src = MockTenMillionSource {
            rows: 10_000_000,
            cols: vec![
                VirtualGridColumn {
                    title: "id".into(),
                    width: Some(110.0),
                    mono: true,
                    align: TextAlign::Right,
                    is_numeric: true,
                },
                VirtualGridColumn {
                    title: "code".into(),
                    width: Some(180.0),
                    mono: false,
                    align: TextAlign::Left,
                    is_numeric: false,
                },
                VirtualGridColumn {
                    title: "note".into(),
                    width: Some(160.0),
                    mono: false,
                    align: TextAlign::Left,
                    is_numeric: false,
                },
            ],
        };
        let state = VirtualGridViewState {
            scroll_row: 9_999_970,
            scroll_col: 0,
            visible_rows: 20,
            row_height: 24.0,
            viewport_width: 900.0,
            col_widths: &[110.0, 180.0, 160.0],
            visible_total: 10_000_000,
            is_filtered: false,
            streaming: false,
            busy_label: None,
            sort_col: Some((0, SortDirection::Asc)),
            selected_row: Some(9_999_975),
            selected_cell: Some((9_999_975, 1)),
            clear_filter_label: "Clear filter",
        };
        let actions = VirtualGridActions {
            sort_col: sort_act,
            resize_col: resize_act,
            select_row: row_act,
            select_cell: cell_act,
            vscroll_track: 500,
            hscroll_track: 501,
            hscroll_left: 502,
            hscroll_right: 503,
            stop_streaming: Some(504),
            clear_filter: Some(505),
        };

        let root = col()
            .w_full()
            .h_full()
            .child(z_virtual_grid(&src, &state, &actions, |r| r, None, &theme));
        let mut tree = UiTree::new();
        let mut measurer = SimpleTextMeasurer;
        tree.build_and_layout(root, 960.0, 620.0, &mut measurer);
        let mut dl = DrawList::default();
        tree.collect_draw_list(Rect::new(0.0, 0.0, 960.0, 620.0), None, true, &mut dl);
        assert!(tree.node_count() > 40 && tree.node_count() < 400);
        assert!(!dl.quads.is_empty() && !dl.texts.is_empty());
    }
}
