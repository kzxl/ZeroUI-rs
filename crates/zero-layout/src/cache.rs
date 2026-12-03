#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Avail {
    Definite(f32),
    MinContent,
    MaxContent,
}

impl Avail {
    #[inline]
    pub fn into_option(self) -> Option<f32> {
        match self {
            Self::Definite(v) => Some(v),
            Self::MinContent | Self::MaxContent => None,
        }
    }

    #[inline]
    pub fn maybe_sub(self, delta: f32) -> Self {
        match self {
            Self::Definite(v) => Self::Definite((v - delta).max(0.0)),
            other => other,
        }
    }

    #[inline]
    pub fn or_known(self, known: Option<f32>) -> Self {
        match known {
            Some(v) => Self::Definite(v),
            None => self,
        }
    }

    #[inline]
    fn key_bits(self) -> (u8, u32) {
        match self {
            Self::Definite(v) => (0, v.to_bits()),
            Self::MinContent => (1, 0),
            Self::MaxContent => (2, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    MeasureOnly,
    PerformLayout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SizeProbe {
    Normal = 0,
    IgnoreWidth = 1,
    IgnoreHeight = 2,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

impl Size {
    pub const ZERO: Self = Self { w: 0.0, h: 0.0 };
}

pub mod dirty_flags {
    pub const CLEAN: u8 = 0;
    pub const SELF: u8 = 1;
    pub const SUBTREE: u8 = 2;
    pub const NEEDS_ROUND: u8 = 4;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CacheKey {
    known_w: u64,
    known_h: u64,
    avail_w: (u8, u32),
    avail_h: (u8, u32),
    probe: u8,
}

impl CacheKey {
    #[inline]
    fn new(
        known_w: Option<f32>,
        known_h: Option<f32>,
        avail_w: Avail,
        avail_h: Avail,
        probe: SizeProbe,
    ) -> Self {
        Self {
            known_w: known_w.map_or(u64::MAX, |v| v.to_bits() as u64),
            known_h: known_h.map_or(u64::MAX, |v| v.to_bits() as u64),
            avail_w: avail_w.key_bits(),
            avail_h: avail_h.key_bits(),
            probe: probe as u8,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct CacheEntry {
    key: CacheKey,
    size: Size,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LayoutCache {
    measure_slots: [Option<CacheEntry>; 4],
    next_slot: u8,
    layout_slot: Option<CacheEntry>,
}

impl LayoutCache {
    #[inline]
    pub fn clear(&mut self) {
        self.measure_slots = [None; 4];
        self.next_slot = 0;
        self.layout_slot = None;
    }

    #[inline]
    pub fn get(
        &self,
        known_w: Option<f32>,
        known_h: Option<f32>,
        avail_w: Avail,
        avail_h: Avail,
        mode: RunMode,
        probe: SizeProbe,
    ) -> Option<Size> {
        let key = CacheKey::new(known_w, known_h, avail_w, avail_h, probe);
        match mode {
            RunMode::PerformLayout => {
                if let Some(entry) = self.layout_slot {
                    if entry.key == key {
                        return Some(entry.size);
                    }
                }
                None
            }
            RunMode::MeasureOnly => {
                if let Some(entry) = self.layout_slot {
                    if entry.key == key {
                        return Some(entry.size);
                    }
                }
                for entry in self.measure_slots.iter().flatten() {
                    if entry.key == key {
                        return Some(entry.size);
                    }
                }
                None
            }
        }
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn store(
        &mut self,
        known_w: Option<f32>,
        known_h: Option<f32>,
        avail_w: Avail,
        avail_h: Avail,
        mode: RunMode,
        probe: SizeProbe,
        size: Size,
    ) {
        let key = CacheKey::new(known_w, known_h, avail_w, avail_h, probe);
        let entry = CacheEntry { key, size };
        match mode {
            RunMode::PerformLayout => {
                self.layout_slot = Some(entry);
            }
            RunMode::MeasureOnly => {
                for existing in self.measure_slots.iter_mut().flatten() {
                    if existing.key == key {
                        *existing = entry;
                        return;
                    }
                }
                let idx = (self.next_slot as usize) & 3;
                self.measure_slots[idx] = Some(entry);
                self.next_slot = self.next_slot.wrapping_add(1);
            }
        }
    }
}
