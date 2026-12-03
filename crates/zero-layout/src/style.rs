#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Length {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
}

impl Length {
    #[inline]
    pub fn resolve(self, parent_dim: Option<f32>) -> Option<f32> {
        match self {
            Self::Auto => None,
            Self::Px(v) => Some(v),
            Self::Percent(p) => parent_dim.map(|pd| pd * p),
        }
    }

    #[inline]
    pub fn is_auto(self) -> bool {
        matches!(self, Self::Auto)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    #[inline]
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    #[inline]
    pub const fn xy(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    #[inline]
    pub fn horiz(self) -> f32 {
        self.left + self.right
    }

    #[inline]
    pub fn vert(self) -> f32 {
        self.top + self.bottom
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Display {
    #[default]
    Flex,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDir {
    Row,
    #[default]
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Overflow {
    #[default]
    Visible,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Position {
    #[default]
    Relative,
    Absolute,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutStyle {
    pub display: Display,
    pub flex_wrap: FlexWrap,
    pub grid_cols: u16,
    pub direction: FlexDir,
    pub width: Length,
    pub height: Length,
    pub min_width: Length,
    pub min_height: Length,
    pub max_width: Length,
    pub max_height: Length,
    pub padding: Edges,
    pub margin: Edges,
    pub gap: f32,
    pub row_gap: Option<f32>,
    pub col_gap: Option<f32>,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub align_items: Align,
    pub align_self: Option<Align>,
    pub justify_content: Justify,
    pub aspect_ratio: Option<f32>,
    pub overflow: Overflow,
    pub position: Position,
    pub inset_top: Option<f32>,
    pub inset_right: Option<f32>,
    pub inset_bottom: Option<f32>,
    pub inset_left: Option<f32>,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: Display::Flex,
            flex_wrap: FlexWrap::NoWrap,
            grid_cols: 0,
            direction: FlexDir::Column,
            width: Length::Auto,
            height: Length::Auto,
            min_width: Length::Auto,
            min_height: Length::Auto,
            max_width: Length::Auto,
            max_height: Length::Auto,
            padding: Edges::ZERO,
            margin: Edges::ZERO,
            gap: 0.0,
            row_gap: None,
            col_gap: None,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            align_items: Align::Stretch,
            align_self: None,
            justify_content: Justify::Start,
            aspect_ratio: None,
            overflow: Overflow::Visible,
            position: Position::Relative,
            inset_top: None,
            inset_right: None,
            inset_bottom: None,
            inset_left: None,
        }
    }
}

impl LayoutStyle {
    #[inline]
    pub fn is_grid(&self) -> bool {
        self.display == Display::Grid || self.grid_cols > 0
    }

    #[inline]
    pub fn resolved_col_gap(&self) -> f32 {
        self.col_gap.unwrap_or(self.gap).max(0.0)
    }

    #[inline]
    pub fn resolved_row_gap(&self) -> f32 {
        self.row_gap.unwrap_or(self.gap).max(0.0)
    }
}
