mod a11y_snapshot;
mod paint;

pub use paint::{compute_image_rect, HitResult};

use crate::a11y::A11yProps;
use crate::custom_paint::{CustomPainter, HitRegion};
use crate::draw::Rect;
use crate::element::{ActionId, Element, ElementKind};
use crate::style::{
    Align, DisplayMode, FlexDir, FlexWrapMode, Justify, Length, Overflow, PositionMode, Style,
};
use zero_layout::{
    Align as LAlign, Avail as LAvail, Display as LDisplay, Edges as LEdges, FlexDir as LFlexDir,
    FlexWrap as LFlexWrap, Justify as LJustify, LayoutStyle, LayoutTree, Length as LLength,
    NodeId as LayoutNodeId, Overflow as LOverflow, Position as LPosition, Size as LSize,
};

pub trait TextMeasurer {
    fn measure(
        &mut self,
        text: &str,
        font_size: f32,
        bold: bool,
        mono: bool,
        max_width: Option<f32>,
    ) -> (f32, f32);
}

#[derive(Default)]
pub struct SimpleTextMeasurer;

impl TextMeasurer for SimpleTextMeasurer {
    fn measure(
        &mut self,
        text: &str,
        font_size: f32,
        _bold: bool,
        mono: bool,
        _max_width: Option<f32>,
    ) -> (f32, f32) {
        let char_w = if mono { font_size * 0.60 } else { font_size * 0.54 };
        let w = (text.chars().count() as f32 * char_w).max(1.0);
        let h = (font_size * 1.35).ceil();
        (w, h)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReconcileStats {
    pub reused_nodes: usize,
    pub created_nodes: usize,
    pub removed_nodes: usize,
    pub layout_dirty_nodes: usize,
    pub memo_skipped_subtrees: usize,
    pub partial_relayouts: usize,
    pub layout_skipped: bool,
}

pub(super) struct ArenaNode {
    pub(super) style: Style,
    pub(super) kind: ElementKind,
    pub(super) on_click: Option<ActionId>,
    pub(super) on_drag: Option<ActionId>,
    pub(super) children: Vec<usize>,
    pub(super) layout_id: LayoutNodeId,
    pub(super) last_measured: Option<(f32, f32)>,
    pub(super) memo_key: Option<u64>,
    pub(super) a11y: Option<Box<A11yProps>>,
    pub(super) stop_pointer: bool,
    pub(super) focus_trap: bool,
    pub(super) disabled: bool,
    pub(super) portal: bool,
    pub(super) has_portal: bool,
    pub(super) custom_paint: Option<CustomPainter>,
    pub(super) hit_region: Option<HitRegion>,
}

/// Incremental retained-arena UI tree backed by `zero-layout` Flexbox/Grid layout, viewport culling, and layered hit-testing.
pub struct UiTree {
    pub(super) nodes: Vec<Option<ArenaNode>>,
    pub(super) rects: Vec<Rect>,
    pub(super) free_slots: Vec<usize>,
    pub(super) live_count: usize,
    pub(super) root_idx: Option<usize>,
    pub(super) layout: LayoutTree,
    pub(super) layout_to_arena: Vec<usize>,
    pub(super) last_viewport: (f32, f32),
    pub(super) last_stats: ReconcileStats,
}

impl Default for UiTree {
    fn default() -> Self {
        Self::new()
    }
}

impl UiTree {
    pub fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(256),
            rects: Vec::with_capacity(256),
            free_slots: Vec::new(),
            live_count: 0,
            root_idx: None,
            layout: LayoutTree::new(),
            layout_to_arena: Vec::with_capacity(256),
            last_viewport: (-1.0, -1.0),
            last_stats: ReconcileStats::default(),
        }
    }

    pub fn node_count(&self) -> usize {
        self.live_count
    }

    pub fn last_reconcile_stats(&self) -> ReconcileStats {
        self.last_stats
    }

    #[inline]
    fn bind_layout_node(&mut self, layout_id: LayoutNodeId, arena_idx: usize) {
        let li = layout_id.0 as usize;
        if li >= self.layout_to_arena.len() {
            self.layout_to_arena.resize(li + 1, usize::MAX);
        }
        self.layout_to_arena[li] = arena_idx;
    }

    pub fn build_and_layout(
        &mut self,
        root: Element,
        viewport_w: f32,
        viewport_h: f32,
        measurer: &mut dyn TextMeasurer,
    ) {
        let vw = viewport_w.max(1.0);
        let vh = viewport_h.max(1.0);
        let mut stats = ReconcileStats::default();

        let mut dirty_boundaries: Vec<usize> = Vec::new();
        let mut scroll_only_roots: Vec<usize> = Vec::new();
        let (root_idx, root_dirty) = if let Some(existing_root) = self.root_idx {
            let dirty = self.reconcile_node(
                existing_root,
                root,
                measurer,
                &mut stats,
                &mut dirty_boundaries,
                &mut scroll_only_roots,
            );
            (existing_root, dirty)
        } else {
            let idx = self.insert_element(root, measurer, &mut stats);
            self.root_idx = Some(idx);
            (idx, true)
        };

        let viewport_changed =
            (vw - self.last_viewport.0).abs() > 0.01 || (vh - self.last_viewport.1).abs() > 0.01;

        if !root_dirty && !viewport_changed && dirty_boundaries.is_empty() {
            if !scroll_only_roots.is_empty() {
                scroll_only_roots.sort_unstable();
                scroll_only_roots.dedup();
                for &s_idx in &scroll_only_roots {
                    if self.nodes.get(s_idx).and_then(|n| n.as_ref()).is_some() {
                        let s_rect = self.rects[s_idx];
                        self.flatten_rects_from_boundary(s_idx, s_rect);
                    }
                }
            }
            stats.layout_skipped = true;
            self.last_stats = stats;
            return;
        }

        if root_dirty || viewport_changed {
            let root_layout = self.nodes[root_idx]
                .as_ref()
                .expect("root node present")
                .layout_id;
            let nodes_ref = &self.nodes;
            let l2a = &self.layout_to_arena;
            self.layout.compute_layout(
                root_layout,
                vw,
                vh,
                &mut |node_id, known_w, known_h, avail_w, avail_h| {
                    measure_layout_leaf(
                        node_id,
                        known_w,
                        known_h,
                        avail_w,
                        avail_h,
                        l2a,
                        nodes_ref,
                        measurer,
                    )
                },
            );
            self.flatten_rects(root_idx, 0.0, 0.0);
        } else {
            dirty_boundaries.sort_unstable();
            dirty_boundaries.dedup();
            stats.partial_relayouts = dirty_boundaries.len();
            for &b_idx in &dirty_boundaries {
                let Some(b_node) = self.nodes[b_idx].as_ref() else {
                    continue;
                };
                let b_layout = b_node.layout_id;
                let b_rect = self.rects[b_idx];
                let nodes_ref = &self.nodes;
                let l2a = &self.layout_to_arena;
                self.layout.compute_subtree(
                    b_layout,
                    b_rect.w.max(1.0),
                    b_rect.h.max(1.0),
                    &mut |node_id, known_w, known_h, avail_w, avail_h| {
                        measure_layout_leaf(
                            node_id,
                            known_w,
                            known_h,
                            avail_w,
                            avail_h,
                            l2a,
                            nodes_ref,
                            measurer,
                        )
                    },
                );
                self.flatten_rects_from_boundary(b_idx, b_rect);
            }
            if !scroll_only_roots.is_empty() {
                scroll_only_roots.sort_unstable();
                scroll_only_roots.dedup();
                for &s_idx in &scroll_only_roots {
                    if !dirty_boundaries.contains(&s_idx)
                        && self.nodes.get(s_idx).and_then(|n| n.as_ref()).is_some()
                    {
                        let s_rect = self.rects[s_idx];
                        self.flatten_rects_from_boundary(s_idx, s_rect);
                    }
                }
            }
        }

        self.last_viewport = (vw, vh);
        self.last_stats = stats;
    }

    fn alloc_slot(&mut self) -> usize {
        if let Some(slot) = self.free_slots.pop() {
            slot
        } else {
            let slot = self.nodes.len();
            self.nodes.push(None);
            self.rects.push(Rect::default());
            slot
        }
    }

    fn insert_element(
        &mut self,
        el: Element,
        measurer: &mut dyn TextMeasurer,
        stats: &mut ReconcileStats,
    ) -> usize {
        let idx = self.alloc_slot();
        let layout_style = to_layout_style(&el.style);
        let layout_id = self.layout.new_leaf(layout_style);
        self.bind_layout_node(layout_id, idx);

        let measured = match &el.kind {
            ElementKind::Text(txt) => {
                Some(measurer.measure(txt, el.style.font_size, el.style.bold, el.style.mono, None))
            }
            _ => None,
        };

        let has_children = !el.children.is_empty();
        let memo_key = el.memo_key;
        let is_portal = el.portal;
        self.nodes[idx] = Some(ArenaNode {
            style: el.style,
            kind: el.kind,
            on_click: el.on_click,
            on_drag: el.on_drag,
            children: Vec::with_capacity(el.children.len()),
            layout_id,
            last_measured: measured,
            memo_key,
            a11y: el.a11y,
            stop_pointer: el.stop_pointer,
            focus_trap: el.focus_trap,
            disabled: el.disabled,
            portal: is_portal,
            has_portal: is_portal,
            custom_paint: el.custom_paint,
            hit_region: el.hit_region,
        });
        self.live_count += 1;
        stats.created_nodes += 1;
        stats.layout_dirty_nodes += 1;

        if has_children {
            let mut child_layout_ids = Vec::with_capacity(el.children.len());
            let mut child_indices = Vec::with_capacity(el.children.len());
            let mut any_child_portal = false;
            for child in el.children {
                let c_idx = self.insert_element(child, measurer, stats);
                let c_node = self.nodes[c_idx].as_ref().unwrap();
                let c_layout = c_node.layout_id;
                any_child_portal |= c_node.has_portal;
                child_layout_ids.push(c_layout);
                child_indices.push(c_idx);
            }
            self.layout.set_children(layout_id, &child_layout_ids);
            let node_mut = self.nodes[idx].as_mut().unwrap();
            node_mut.children = child_indices;
            node_mut.has_portal = is_portal || any_child_portal;
        }

        idx
    }

    fn remove_subtree(&mut self, idx: usize, stats: &mut ReconcileStats) {
        let Some(mut node) = self.nodes[idx].take() else {
            return;
        };
        for c_idx in node.children.drain(..) {
            self.remove_subtree(c_idx, stats);
        }
        let li = node.layout_id.0 as usize;
        if li < self.layout_to_arena.len() {
            self.layout_to_arena[li] = usize::MAX;
        }
        self.layout.remove(node.layout_id);
        self.free_slots.push(idx);
        self.live_count = self.live_count.saturating_sub(1);
        stats.removed_nodes += 1;
    }

    fn reconcile_node(
        &mut self,
        idx: usize,
        mut el: Element,
        measurer: &mut dyn TextMeasurer,
        stats: &mut ReconcileStats,
        dirty_boundaries: &mut Vec<usize>,
        scroll_only_roots: &mut Vec<usize>,
    ) -> bool {
        if let Some(new_key) = el.memo_key {
            if self.nodes[idx].as_ref().and_then(|n| n.memo_key) == Some(new_key) {
                stats.reused_nodes += 1;
                stats.memo_skipped_subtrees += 1;
                return false;
            }
        }
        stats.reused_nodes += 1;
        let new_children = std::mem::take(&mut el.children);

        let (layout_id, self_dirty, old_children_len) = {
            let node = self.nodes[idx].as_mut().expect("reconcile node exists");
            let mut node_dirty = false;

            let layout_style_changed = !node.style.layout_eq(&el.style);
            let scroll_changed = !node.style.scroll_eq(&el.style);
            let font_changed = node.style.font_size.to_bits() != el.style.font_size.to_bits()
                || node.style.bold != el.style.bold
                || node.style.mono != el.style.mono;

            if layout_style_changed {
                self.layout
                    .set_style(node.layout_id, to_layout_style(&el.style));
                node_dirty = true;
            } else if scroll_changed {
                scroll_only_roots.push(idx);
            }
            node.style = el.style;
            node.on_click = el.on_click;
            node.on_drag = el.on_drag;
            node.memo_key = el.memo_key;
            node.a11y = el.a11y;
            node.stop_pointer = el.stop_pointer;
            node.focus_trap = el.focus_trap;
            node.disabled = el.disabled;
            node.portal = el.portal;
            node.custom_paint = el.custom_paint;
            node.hit_region = el.hit_region;

            match (&mut node.kind, el.kind) {
                (ElementKind::Text(old_txt), ElementKind::Text(new_txt)) => {
                    if *old_txt != new_txt || font_changed {
                        let new_m = measurer.measure(
                            &new_txt,
                            node.style.font_size,
                            node.style.bold,
                            node.style.mono,
                            None,
                        );
                        *old_txt = new_txt;
                        let cur_w = self.rects[idx].w;
                        let may_wrap = cur_w <= 0.0
                            || node.last_measured.is_none_or(|m| m.0 > cur_w + 1.0)
                            || new_m.0 > cur_w + 1.0;
                        if may_wrap || node.last_measured != Some(new_m) {
                            node.last_measured = Some(new_m);
                            self.layout.mark_dirty(node.layout_id);
                            node_dirty = true;
                        }
                    }
                }
                (old_kind, ElementKind::Text(new_txt)) => {
                    let new_m = measurer.measure(
                        &new_txt,
                        node.style.font_size,
                        node.style.bold,
                        node.style.mono,
                        None,
                    );
                    *old_kind = ElementKind::Text(new_txt);
                    node.last_measured = Some(new_m);
                    self.layout.mark_dirty(node.layout_id);
                    node_dirty = true;
                }
                (
                    ElementKind::Image {
                        handle,
                        fit,
                        zoom,
                        pan,
                        img_size,
                        transform,
                    },
                    ElementKind::Image {
                        handle: nh,
                        fit: nf,
                        zoom: nz,
                        pan: np,
                        img_size: ns,
                        transform: nt,
                    },
                ) => {
                    *handle = nh;
                    *fit = nf;
                    *zoom = nz;
                    *pan = np;
                    *img_size = ns;
                    *transform = nt;
                }
                (ElementKind::Container, ElementKind::Container) => {}
                (ElementKind::Canvas(old_ops), ElementKind::Canvas(new_ops)) => {
                    *old_ops = new_ops;
                }
                (old_kind, new_kind) => {
                    *old_kind = new_kind;
                    node.last_measured = None;
                    self.layout.mark_dirty(node.layout_id);
                    node_dirty = true;
                }
            }

            if node_dirty {
                stats.layout_dirty_nodes += 1;
            }
            (node.layout_id, node_dirty, node.children.len())
        };

        let new_len = new_children.len();
        let common = old_children_len.min(new_len);
        let mut iter = new_children.into_iter();
        let mut inner_dirty = false;

        for pos in 0..common {
            let child_el = iter.next().unwrap();
            let c_idx = self.nodes[idx].as_ref().unwrap().children[pos];
            if self.reconcile_node(
                c_idx,
                child_el,
                measurer,
                stats,
                dirty_boundaries,
                scroll_only_roots,
            ) {
                inner_dirty = true;
            }
        }

        if new_len != old_children_len {
            if new_len > old_children_len {
                let mut added_indices = Vec::with_capacity(new_len - old_children_len);
                for extra_el in iter {
                    let c_idx = self.insert_element(extra_el, measurer, stats);
                    added_indices.push(c_idx);
                }
                self.nodes[idx]
                    .as_mut()
                    .unwrap()
                    .children
                    .extend(added_indices);
            } else {
                let removed: Vec<usize> = self.nodes[idx]
                    .as_mut()
                    .unwrap()
                    .children
                    .drain(new_len..)
                    .collect();
                for r_idx in removed {
                    self.remove_subtree(r_idx, stats);
                }
            }

            let child_layout_ids: Vec<LayoutNodeId> = self.nodes[idx]
                .as_ref()
                .unwrap()
                .children
                .iter()
                .map(|&c_idx| self.nodes[c_idx].as_ref().unwrap().layout_id)
                .collect();
            self.layout.set_children(layout_id, &child_layout_ids);
            inner_dirty = true;
            stats.layout_dirty_nodes += 1;
        }

        let any_child_portal = self.nodes[idx]
            .as_ref()
            .unwrap()
            .children
            .iter()
            .any(|&c_idx| self.nodes[c_idx].as_ref().is_some_and(|c| c.has_portal));
        if let Some(node_mut) = self.nodes[idx].as_mut() {
            node_mut.has_portal = node_mut.portal || any_child_portal;
        }

        if !self_dirty && inner_dirty {
            let is_boundary = self.nodes[idx]
                .as_ref()
                .is_some_and(|n| is_relayout_boundary(n, self.rects[idx]));
            if is_boundary {
                dirty_boundaries.push(idx);
                return false;
            }
        }

        self_dirty || inner_dirty
    }

    fn flatten_rects(&mut self, idx: usize, parent_x: f32, parent_y: f32) {
        let (layout_id, scroll_x, scroll_y, child_count) = {
            let node = self.nodes[idx].as_ref().expect("flatten node exists");
            (
                node.layout_id,
                node.style.scroll_x,
                node.style.scroll_y,
                node.children.len(),
            )
        };
        let lr = self.layout.local_rect(layout_id);
        let abs = Rect {
            x: parent_x + lr.x,
            y: parent_y + lr.y,
            w: lr.w,
            h: lr.h,
        };
        self.rects[idx] = abs;

        let child_origin_x = abs.x - scroll_x;
        let child_origin_y = abs.y - scroll_y;
        for c in 0..child_count {
            let c_idx = self.nodes[idx].as_ref().unwrap().children[c];
            self.flatten_rects(c_idx, child_origin_x, child_origin_y);
        }
    }

    fn flatten_rects_from_boundary(&mut self, idx: usize, boundary_rect: Rect) {
        let (scroll_x, scroll_y, child_count) = {
            let node = self.nodes[idx].as_ref().expect("boundary node exists");
            (node.style.scroll_x, node.style.scroll_y, node.children.len())
        };
        self.rects[idx] = boundary_rect;
        let child_origin_x = boundary_rect.x - scroll_x;
        let child_origin_y = boundary_rect.y - scroll_y;
        for c in 0..child_count {
            let c_idx = self.nodes[idx].as_ref().unwrap().children[c];
            self.flatten_rects(c_idx, child_origin_x, child_origin_y);
        }
    }
}

#[inline]
fn is_relayout_boundary(node: &ArenaNode, rect: Rect) -> bool {
    matches!(node.kind, ElementKind::Container)
        && rect.w > 0.0
        && rect.h > 0.0
        && (node.style.contain_layout
            || (matches!(node.style.width, Length::Px(_))
                && matches!(node.style.height, Length::Px(_))))
}

#[allow(clippy::too_many_arguments)]
fn measure_layout_leaf(
    node_id: LayoutNodeId,
    known_w: Option<f32>,
    known_h: Option<f32>,
    avail_w: LAvail,
    _avail_h: LAvail,
    layout_to_arena: &[usize],
    nodes_ref: &[Option<ArenaNode>],
    measurer: &mut dyn TextMeasurer,
) -> LSize {
    if let (Some(w), Some(h)) = (known_w, known_h) {
        return LSize { w, h };
    }
    let Some(&idx) = layout_to_arena.get(node_id.0 as usize) else {
        return LSize::ZERO;
    };
    if idx == usize::MAX {
        return LSize::ZERO;
    }
    let Some(node) = nodes_ref.get(idx).and_then(|n| n.as_ref()) else {
        return LSize::ZERO;
    };
    match &node.kind {
        ElementKind::Text(txt) => {
            let st = &node.style;
            let max_w = match (known_w, avail_w) {
                (Some(w), _) => Some(w),
                (None, LAvail::Definite(w)) => Some(w),
                _ => None,
            };
            let (mw, mh) = measurer.measure(txt, st.font_size, st.bold, st.mono, max_w);
            LSize {
                w: known_w.unwrap_or(mw),
                h: known_h.unwrap_or(mh),
            }
        }
        _ => LSize::ZERO,
    }
}

#[inline]
fn to_len(len: Length) -> LLength {
    match len {
        Length::Auto => LLength::Auto,
        Length::Px(v) => LLength::Px(v),
        Length::Percent(p) => LLength::Percent(p),
    }
}

#[inline]
fn to_align(a: Align) -> LAlign {
    match a {
        Align::Start => LAlign::Start,
        Align::Center => LAlign::Center,
        Align::End => LAlign::End,
        Align::Stretch => LAlign::Stretch,
    }
}

fn to_layout_style(st: &Style) -> LayoutStyle {
    let is_grid = st.display == DisplayMode::Grid || st.grid_cols > 0;
    LayoutStyle {
        display: if is_grid {
            LDisplay::Grid
        } else {
            LDisplay::Flex
        },
        flex_wrap: match st.flex_wrap {
            FlexWrapMode::NoWrap => LFlexWrap::NoWrap,
            FlexWrapMode::Wrap => LFlexWrap::Wrap,
        },
        grid_cols: if is_grid && st.grid_cols > 0 {
            st.grid_cols
        } else {
            0
        },
        direction: match st.direction {
            FlexDir::Row => LFlexDir::Row,
            FlexDir::Column => LFlexDir::Column,
        },
        width: to_len(st.width),
        height: to_len(st.height),
        min_width: to_len(st.min_width),
        min_height: to_len(st.min_height),
        max_width: to_len(st.max_width),
        max_height: to_len(st.max_height),
        padding: LEdges {
            top: st.padding.top,
            right: st.padding.right,
            bottom: st.padding.bottom,
            left: st.padding.left,
        },
        margin: LEdges {
            top: st.margin.top,
            right: st.margin.right,
            bottom: st.margin.bottom,
            left: st.margin.left,
        },
        gap: st.gap,
        row_gap: st.row_gap,
        col_gap: st.col_gap,
        flex_grow: st.flex_grow,
        flex_shrink: st.flex_shrink,
        align_items: to_align(st.align_items),
        align_self: st.align_self.map(to_align),
        justify_content: match st.justify_content {
            Justify::Start => LJustify::Start,
            Justify::Center => LJustify::Center,
            Justify::End => LJustify::End,
            Justify::SpaceBetween => LJustify::SpaceBetween,
        },
        aspect_ratio: st.aspect_ratio,
        overflow: match st.overflow {
            Overflow::Visible => LOverflow::Visible,
            Overflow::Hidden => LOverflow::Hidden,
        },
        position: match st.position {
            PositionMode::Relative => LPosition::Relative,
            PositionMode::Absolute => LPosition::Absolute,
        },
        inset_top: st.inset_top,
        inset_right: st.inset_right,
        inset_bottom: st.inset_bottom,
        inset_left: st.inset_left,
    }
}
