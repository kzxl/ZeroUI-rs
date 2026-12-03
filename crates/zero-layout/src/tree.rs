use crate::cache::{dirty_flags, Avail, LayoutCache, LayoutRect, RunMode, Size, SizeProbe};
use crate::solver::{self, FlexItem};
use crate::style::LayoutStyle;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u32);

#[derive(Default)]
pub(crate) struct SolverScratch {
    pub flex_items: Vec<FlexItem>,
    pub node_ids: Vec<NodeId>,
    pub lines: Vec<Range<usize>>,
    pub floats: Vec<f32>,
}

pub struct LayoutTree {
    pub(crate) styles: Vec<LayoutStyle>,
    pub(crate) children: Vec<Vec<NodeId>>,
    pub(crate) parents: Vec<Option<NodeId>>,
    pub(crate) local_rects: Vec<LayoutRect>,
    pub(crate) caches: Vec<LayoutCache>,
    pub(crate) dirty: Vec<u8>,
    pub(crate) alive: Vec<bool>,
    free_slots: Vec<u32>,
    pub(crate) scratch: SolverScratch,
}

impl Default for LayoutTree {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutTree {
    pub fn new() -> Self {
        Self::with_capacity(256)
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            styles: Vec::with_capacity(cap),
            children: Vec::with_capacity(cap),
            parents: Vec::with_capacity(cap),
            local_rects: Vec::with_capacity(cap),
            caches: Vec::with_capacity(cap),
            dirty: Vec::with_capacity(cap),
            alive: Vec::with_capacity(cap),
            free_slots: Vec::new(),
            scratch: SolverScratch {
                flex_items: Vec::with_capacity(128),
                node_ids: Vec::with_capacity(128),
                lines: Vec::with_capacity(32),
                floats: Vec::with_capacity(64),
            },
        }
    }

    #[inline]
    pub fn new_leaf(&mut self, style: LayoutStyle) -> NodeId {
        if let Some(slot) = self.free_slots.pop() {
            let idx = slot as usize;
            self.styles[idx] = style;
            self.children[idx].clear();
            self.parents[idx] = None;
            self.local_rects[idx] = LayoutRect::default();
            self.caches[idx].clear();
            self.dirty[idx] = dirty_flags::SELF | dirty_flags::SUBTREE;
            self.alive[idx] = true;
            NodeId(slot)
        } else {
            let slot = self.styles.len() as u32;
            self.styles.push(style);
            self.children.push(Vec::new());
            self.parents.push(None);
            self.local_rects.push(LayoutRect::default());
            self.caches.push(LayoutCache::default());
            self.dirty.push(dirty_flags::SELF | dirty_flags::SUBTREE);
            self.alive.push(true);
            NodeId(slot)
        }
    }

    #[inline]
    pub fn set_style(&mut self, id: NodeId, style: LayoutStyle) {
        let idx = id.0 as usize;
        if idx < self.alive.len() && self.alive[idx] && self.styles[idx] != style {
            self.styles[idx] = style;
            self.mark_dirty(id);
        }
    }

    #[inline]
    pub fn style(&self, id: NodeId) -> LayoutStyle {
        self.styles[id.0 as usize]
    }

    pub fn set_children(&mut self, id: NodeId, new_children: &[NodeId]) {
        let idx = id.0 as usize;
        if idx >= self.alive.len() || !self.alive[idx] {
            return;
        }
        let old = std::mem::take(&mut self.children[idx]);
        for c in old {
            let c_idx = c.0 as usize;
            if c_idx < self.parents.len() && self.parents[c_idx] == Some(id) {
                self.parents[c_idx] = None;
            }
        }
        let mut list = Vec::with_capacity(new_children.len());
        for &c in new_children {
            let c_idx = c.0 as usize;
            if c_idx < self.alive.len() && self.alive[c_idx] {
                self.parents[c_idx] = Some(id);
                list.push(c);
            }
        }
        self.children[idx] = list;
        self.mark_dirty(id);
    }

    pub fn remove(&mut self, id: NodeId) {
        let idx = id.0 as usize;
        if idx >= self.alive.len() || !self.alive[idx] {
            return;
        }
        if let Some(parent) = self.parents[idx].take() {
            let p_idx = parent.0 as usize;
            if p_idx < self.alive.len() && self.alive[p_idx] {
                self.children[p_idx].retain(|&c| c != id);
                self.mark_dirty(parent);
            }
        }
        let kids = std::mem::take(&mut self.children[idx]);
        for c in kids {
            let c_idx = c.0 as usize;
            if c_idx < self.parents.len() && self.parents[c_idx] == Some(id) {
                self.parents[c_idx] = None;
            }
        }
        self.caches[idx].clear();
        self.alive[idx] = false;
        self.free_slots.push(id.0);
    }

    #[inline]
    pub fn mark_dirty(&mut self, id: NodeId) {
        let idx = id.0 as usize;
        if idx >= self.alive.len() || !self.alive[idx] {
            return;
        }
        self.dirty[idx] |= dirty_flags::SELF | dirty_flags::SUBTREE;
        self.caches[idx].clear();
        let mut cur = self.parents[idx];
        while let Some(p) = cur {
            let p_idx = p.0 as usize;
            if p_idx >= self.alive.len() || !self.alive[p_idx] {
                break;
            }
            self.dirty[p_idx] |= dirty_flags::SUBTREE;
            self.caches[p_idx].clear();
            cur = self.parents[p_idx];
        }
    }

    #[inline]
    pub fn local_rect(&self, id: NodeId) -> LayoutRect {
        self.local_rects[id.0 as usize]
    }

    #[inline]
    pub fn is_dirty(&self, id: NodeId) -> bool {
        self.dirty[id.0 as usize] != dirty_flags::CLEAN
    }

    pub fn compute_layout<F>(
        &mut self,
        root: NodeId,
        avail_w: f32,
        avail_h: f32,
        measure: &mut F,
    ) where
        F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
    {
        let root_idx = root.0 as usize;
        if root_idx >= self.alive.len() || !self.alive[root_idx] {
            return;
        }
        let size = solver::solve_node(
            self,
            root,
            None,
            None,
            Avail::Definite(avail_w),
            Avail::Definite(avail_h),
            RunMode::PerformLayout,
            SizeProbe::Normal,
            measure,
        );
        self.local_rects[root_idx] = LayoutRect {
            x: 0.0,
            y: 0.0,
            w: size.w,
            h: size.h,
        };
        solver::round_layout_subtree(self, root, 0.0, 0.0);
    }

    /// Recomputes layout inside `boundary` using fixed `(avail_w, avail_h)` while preserving
    /// `local_rects[boundary].x` and `local_rects[boundary].y` relative to its parent.
    pub fn compute_subtree<F>(
        &mut self,
        boundary: NodeId,
        avail_w: f32,
        avail_h: f32,
        measure: &mut F,
    ) where
        F: FnMut(NodeId, Option<f32>, Option<f32>, Avail, Avail) -> Size,
    {
        let b_idx = boundary.0 as usize;
        if b_idx >= self.alive.len() || !self.alive[b_idx] {
            return;
        }
        let prev_x = self.local_rects[b_idx].x;
        let prev_y = self.local_rects[b_idx].y;
        let size = solver::solve_node(
            self,
            boundary,
            Some(avail_w),
            Some(avail_h),
            Avail::Definite(avail_w),
            Avail::Definite(avail_h),
            RunMode::PerformLayout,
            SizeProbe::Normal,
            measure,
        );
        self.local_rects[b_idx] = LayoutRect {
            x: 0.0,
            y: 0.0,
            w: size.w,
            h: size.h,
        };
        solver::round_layout_subtree(self, boundary, 0.0, 0.0);
        self.local_rects[b_idx].x = prev_x;
        self.local_rects[b_idx].y = prev_y;
    }
}
