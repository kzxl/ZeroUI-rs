use zero_ui::{
    action_id, ActionId, Color, Density, SortDirection, StatusTone, TextAreaState, TextInputState,
    UiContext, ZTheme,
};

// Window & Chrome Actions
pub const ACT_WIN_DRAG: ActionId = action_id("showcase.win.drag");
pub const ACT_WIN_MIN: ActionId = action_id("showcase.win.min");
pub const ACT_WIN_MAX: ActionId = action_id("showcase.win.max");
pub const ACT_WIN_CLOSE: ActionId = action_id("showcase.win.close");
pub const ACT_TOGGLE_THEME: ActionId = action_id("showcase.theme.toggle");

// Navigation Tabs
pub const ACT_PAGE_HERO: ActionId = action_id("showcase.page.hero");
pub const ACT_PAGE_INPUTS: ActionId = action_id("showcase.page.inputs");
pub const ACT_PAGE_CHARTS: ActionId = action_id("showcase.page.charts");
pub const ACT_PAGE_DATA: ActionId = action_id("showcase.page.data");
pub const ACT_PAGE_OVERLAYS: ActionId = action_id("showcase.page.overlays");

// Density & Accent Presets
pub const ACT_DENSITY_COMPACT: ActionId = action_id("showcase.density.compact");
pub const ACT_DENSITY_STANDARD: ActionId = action_id("showcase.density.standard");
pub const ACT_DENSITY_COMFORTABLE: ActionId = action_id("showcase.density.comfortable");

pub const ACT_ACCENT_SKY: ActionId = action_id("showcase.accent.sky");
pub const ACT_ACCENT_INDIGO: ActionId = action_id("showcase.accent.indigo");
pub const ACT_ACCENT_EMERALD: ActionId = action_id("showcase.accent.emerald");
pub const ACT_ACCENT_AMBER: ActionId = action_id("showcase.accent.amber");
pub const ACT_ACCENT_ROSE: ActionId = action_id("showcase.accent.rose");

// Buttons & Controls
pub const ACT_BTN_DEPLOY: ActionId = action_id("showcase.btn.deploy");
pub const ACT_BTN_EXPORT: ActionId = action_id("showcase.btn.export");
pub const ACT_BTN_INSPECT: ActionId = action_id("showcase.btn.inspect");
pub const ACT_BTN_RESET: ActionId = action_id("showcase.btn.reset");
pub const ACT_BTN_CANCEL: ActionId = action_id("showcase.btn.cancel");
pub const ACT_BTN_GRADIENT: ActionId = action_id("showcase.btn.gradient");
pub const ACT_TOGGLE_LIVE: ActionId = action_id("showcase.toggle.live");
pub const ACT_TOGGLE_GRID: ActionId = action_id("showcase.toggle.grid");
pub const ACT_SEG_0: ActionId = action_id("showcase.seg.0");
pub const ACT_SEG_1: ActionId = action_id("showcase.seg.1");
pub const ACT_SEG_2: ActionId = action_id("showcase.seg.2");

// Inputs & Editors
pub const ACT_INPUT_SEARCH: ActionId = action_id("showcase.input.search");
pub const ACT_INPUT_STYLED: ActionId = action_id("showcase.input.styled");
pub const ACT_INPUT_PASS: ActionId = action_id("showcase.input.pass");
pub const ACT_TEXTAREA_CODE: ActionId = action_id("showcase.textarea.code");
pub const ACT_CHECK_GPU: ActionId = action_id("showcase.check.gpu");
pub const ACT_CHECK_A11Y: ActionId = action_id("showcase.check.a11y");
pub const ACT_SWITCH_VSYNC: ActionId = action_id("showcase.switch.vsync");
pub const ACT_SWITCH_TELEMETRY: ActionId = action_id("showcase.switch.telemetry");
pub const ACT_RADIO_0: ActionId = action_id("showcase.radio.0");
pub const ACT_RADIO_1: ActionId = action_id("showcase.radio.1");
pub const ACT_RADIO_2: ActionId = action_id("showcase.radio.2");
pub const ACT_SLIDER_TRACK: ActionId = action_id("showcase.slider.track");
pub const ACT_SLIDER_DEC: ActionId = action_id("showcase.slider.dec");
pub const ACT_SLIDER_INC: ActionId = action_id("showcase.slider.inc");
pub const ACT_SELECT_TOGGLE: ActionId = action_id("showcase.select.toggle");
pub const ACT_SELECT_OPT_0: ActionId = action_id("showcase.select.0");
pub const ACT_SELECT_OPT_1: ActionId = action_id("showcase.select.1");
pub const ACT_SELECT_OPT_2: ActionId = action_id("showcase.select.2");

// Charts & Knobs
pub const ACT_KNOB_0: ActionId = action_id("showcase.knob.0");
pub const ACT_KNOB_1: ActionId = action_id("showcase.knob.1");
pub const ACT_KNOB_2: ActionId = action_id("showcase.knob.2");
pub const ACT_KNOB_3: ActionId = action_id("showcase.knob.3");
pub const ACT_DONUT_CLICK: ActionId = action_id("showcase.donut.click");

// DataGrid & TreeView
pub const ACT_SPLITTER_V: ActionId = action_id("showcase.splitter.v");
pub const ACT_GRID_SEARCH: ActionId = action_id("showcase.grid.search");
pub const ACT_GRID_CLEAR: ActionId = action_id("showcase.grid.clear");
pub const ACT_GRID_PAGE_UP: ActionId = action_id("showcase.grid.page_up");
pub const ACT_GRID_PAGE_DN: ActionId = action_id("showcase.grid.page_dn");
pub const ACT_GRID_SCROLL_TRACK: ActionId = action_id("showcase.grid.scroll_track");
pub const ACT_SORT_SKU: ActionId = action_id("showcase.grid.sort.sku");
pub const ACT_SORT_LOAD: ActionId = action_id("showcase.grid.sort.load");
pub const ACT_SORT_LATENCY: ActionId = action_id("showcase.grid.sort.latency");
pub const ACT_TREE_TOGGLE_BASE: ActionId = 5_000;
pub const ACT_TREE_SELECT_BASE: ActionId = 6_000;
pub const ACT_GRID_ROW_BASE: ActionId = 20_000;

// Overlays & Lists
pub const ACT_LIST_BASE: ActionId = 7_000;
pub const ACT_OPEN_MODAL: ActionId = action_id("showcase.overlay.modal.open");
pub const ACT_CLOSE_MODAL: ActionId = action_id("showcase.overlay.modal.close");
pub const ACT_CONFIRM_MODAL: ActionId = action_id("showcase.overlay.modal.confirm");
pub const ACT_TOGGLE_MENU: ActionId = action_id("showcase.overlay.menu.toggle");
pub const ACT_CLOSE_MENU: ActionId = action_id("showcase.overlay.menu.close");
pub const ACT_MENU_COPY: ActionId = action_id("showcase.overlay.menu.copy");
pub const ACT_MENU_INSPECT: ActionId = action_id("showcase.overlay.menu.inspect");
pub const ACT_MENU_THEME: ActionId = action_id("showcase.overlay.menu.theme");
pub const ACT_MENU_RESET: ActionId = action_id("showcase.overlay.menu.reset");
pub const ACT_TOGGLE_TOAST: ActionId = action_id("showcase.overlay.toast.toggle");
pub const ACT_DISMISS_TOAST: ActionId = action_id("showcase.overlay.toast.dismiss");
pub const ACT_TOGGLE_TOOLTIP: ActionId = action_id("showcase.overlay.tooltip.toggle");
pub const ACT_RETRY_ERROR: ActionId = action_id("showcase.state.retry");
pub const ACT_EMPTY_CTA: ActionId = action_id("showcase.state.empty_cta");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowcasePage {
    Hero,
    Inputs,
    Charts,
    Data,
    Overlays,
}

impl ShowcasePage {
    pub fn index(self) -> usize {
        match self {
            Self::Hero => 0,
            Self::Inputs => 1,
            Self::Charts => 2,
            Self::Data => 3,
            Self::Overlays => 4,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Hero => "Overview",
            Self::Inputs => "Buttons & Inputs",
            Self::Charts => "2D Vector & Telemetry",
            Self::Data => "10k DataGrid & Tree",
            Self::Overlays => "Overlays & 4-State Matrix",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentPreset {
    Sky,
    Indigo,
    Emerald,
    Amber,
    Rose,
}

impl AccentPreset {
    pub const ALL: [Self; 5] = [
        Self::Sky,
        Self::Indigo,
        Self::Emerald,
        Self::Amber,
        Self::Rose,
    ];

    pub const fn action(self) -> ActionId {
        match self {
            Self::Sky => ACT_ACCENT_SKY,
            Self::Indigo => ACT_ACCENT_INDIGO,
            Self::Emerald => ACT_ACCENT_EMERALD,
            Self::Amber => ACT_ACCENT_AMBER,
            Self::Rose => ACT_ACCENT_ROSE,
        }
    }

    pub const fn color(self, is_dark: bool) -> Color {
        match (self, is_dark) {
            (Self::Sky, true) => Color::hex(0x38BDF8),
            (Self::Sky, false) => Color::hex(0x0284C7),
            (Self::Indigo, true) => Color::hex(0x818CF8),
            (Self::Indigo, false) => Color::hex(0x4F46E5),
            (Self::Emerald, true) => Color::hex(0x34D399),
            (Self::Emerald, false) => Color::hex(0x059669),
            (Self::Amber, true) => Color::hex(0xFBBF24),
            (Self::Amber, false) => Color::hex(0xD97706),
            (Self::Rose, true) => Color::hex(0xFB7185),
            (Self::Rose, false) => Color::hex(0xE11D48),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Sky => "Sky",
            Self::Indigo => "Indigo",
            Self::Emerald => "Emerald",
            Self::Amber => "Amber",
            Self::Rose => "Rose",
        }
    }
}

pub struct DeviceRow {
    pub sku: String,
    pub name: String,
    pub zone: &'static str,
    pub load_pct: f32,
    pub latency_ms: f32,
    pub latency_label: String,
    pub status: StatusTone,
    pub status_label: &'static str,
}

pub struct ShowcaseApp {
    pub page: ShowcasePage,
    pub dark_mode: bool,
    pub density: Density,
    pub accent: AccentPreset,
    pub status_msg: String,

    // Inputs & Buttons
    pub search_input: TextInputState,
    pub styled_input: TextInputState,
    pub password_input: TextInputState,
    pub code_editor: TextAreaState,
    pub checkbox_gpu: bool,
    pub checkbox_a11y: bool,
    pub switch_vsync: bool,
    pub switch_telemetry: bool,
    pub radio_idx: usize,
    pub slider_val: f32,
    pub select_expanded: bool,
    pub region_idx: usize,
    pub segment_idx: usize,
    pub toggle_live: bool,
    pub toggle_grid: bool,

    // Charts & Vector Canvas
    pub knobs: [f32; 4],
    pub donut_highlight: usize,
    pub spark_series_a: Vec<f32>,
    pub spark_series_b: Vec<f32>,
    pub histogram_bins: [i32; 256],

    // DataGrid & Tree
    pub tree_expanded: [bool; 3],
    pub tree_selected: usize,
    pub splitter_w: f32,
    pub grid_search: TextInputState,
    pub grid_rows: Vec<DeviceRow>,
    pub filtered_indices: Vec<usize>,
    pub sort_col: Option<(usize, SortDirection)>,
    pub scroll_row: usize,
    pub selected_row: usize,
    pub list_selected: usize,

    // Overlays
    pub show_modal: bool,
    pub context_menu: Option<(f32, f32)>,
    pub show_toast: bool,
    pub show_tooltip: bool,
    pub toast_tone: StatusTone,
}

impl ShowcaseApp {
    pub fn new() -> Self {
        let mut search_input = TextInputState::default();
        search_input.value = "EtherCAT Servo".to_string();
        search_input.cursor = search_input.value.len();

        let mut styled_input = TextInputState::default();
        styled_input.value = "ZeroUI Pure Rust".to_string();
        styled_input.cursor = styled_input.value.len();

        let mut password_input = TextInputState::default();
        password_input.password = true;
        password_input.value = "zui_live_9821f".to_string();
        password_input.cursor = password_input.value.len();

        let mut code_editor = TextAreaState::default();
        code_editor.value = [
            "fn view(&self, ctx: &UiContext) -> Element {",
            "    let t = &ctx.theme;",
            "    ZCard::new(t)",
            "        .title(\"GPU SDF Pipeline\")",
            "        .header_action(z_badge(\"120 FPS\", t.primary_accent, t.selection_fg))",
            "        .child(z_radial_gauge(\"GPU\", \"68%\", 0.68, 92.0, t.primary_accent, t))",
            "        .child(z_sparkline_auto(self.samples.clone(), 64.0, t.success, true, t))",
            "        .build()",
            "}",
        ]
        .join("\n");
        code_editor.cursor = code_editor.value.len();
        code_editor.visible_lines = 6;

        let zones = ["HCM-FAB1", "HN-CORE2", "DN-EDGE3", "BD-LAB4"];
        let families = [
            "ZeroDrive Servo",
            "EtherCAT Bridge",
            "Vision LineScan",
            "Edge PLC Node",
            "PowerBus PDU",
        ];
        let mut grid_rows = Vec::with_capacity(10_000);
        for i in 0..10_000usize {
            let fam = families[i % families.len()];
            let zone = zones[(i / 3) % zones.len()];
            let load_pct = ((i * 19 + 27) % 97) as f32;
            let latency_ms = 0.12 + ((i * 13) % 48) as f32 * 0.08;
            let (status, status_label) = if i % 17 == 0 {
                (StatusTone::Danger, "FAULT")
            } else if load_pct > 82.0 {
                (StatusTone::Warning, "WARN")
            } else {
                (StatusTone::Success, "ONLINE")
            };
            grid_rows.push(DeviceRow {
                sku: format!("ZUI-{:05}", i + 1),
                name: format!("{fam} M{}", (i % 80) + 10),
                zone,
                load_pct,
                latency_ms,
                latency_label: format!("{latency_ms:.2} ms"),
                status,
                status_label,
            });
        }
        let filtered_indices = (0..grid_rows.len()).collect();

        let spark_series_a = vec![
            18.0, 24.0, 21.0, 32.0, 29.0, 38.0, 35.0, 44.0, 41.0, 52.0, 49.0, 58.0, 53.0, 62.0,
            66.0, 61.0, 69.0, 74.0, 71.0, 79.0,
        ];
        let spark_series_b = vec![
            42.0, 39.0, 46.0, 44.0, 51.0, 48.0, 55.0, 52.0, 49.0, 57.0, 61.0, 59.0, 64.0, 60.0,
            66.0, 69.0, 67.0, 72.0, 70.0, 75.0,
        ];

        let mut histogram_bins = [0i32; 256];
        for (i, bin) in histogram_bins.iter_mut().enumerate() {
            let x = i as f32 / 255.0;
            let p1 = (-(x - 0.28).powi(2) / 0.018).exp() * 92.0;
            let p2 = (-(x - 0.68).powi(2) / 0.025).exp() * 76.0;
            let ripple = ((i as f32 * 0.37).sin() * 6.0).abs();
            *bin = (8.0 + p1 + p2 + ripple) as i32;
        }

        Self {
            page: ShowcasePage::Hero,
            dark_mode: true,
            density: Density::Standard,
            accent: AccentPreset::Sky,
            status_msg: "Pure-Rust GPU UI · 45+ widgets ready".to_string(),

            search_input,
            styled_input,
            password_input,
            code_editor,
            checkbox_gpu: true,
            checkbox_a11y: true,
            switch_vsync: true,
            switch_telemetry: true,
            radio_idx: 1,
            slider_val: 76.0,
            select_expanded: false,
            region_idx: 0,
            segment_idx: 1,
            toggle_live: true,
            toggle_grid: false,

            knobs: [0.72, 0.45, 0.86, 0.58],
            donut_highlight: 0,
            spark_series_a,
            spark_series_b,
            histogram_bins,

            tree_expanded: [true, true, false],
            tree_selected: 1,
            splitter_w: 250.0,
            grid_search: TextInputState::default(),
            grid_rows,
            filtered_indices,
            sort_col: None,
            scroll_row: 0,
            selected_row: 1,
            list_selected: 0,

            show_modal: false,
            context_menu: None,
            show_toast: false,
            show_tooltip: false,
            toast_tone: StatusTone::Success,
        }
    }

    pub fn apply_theme(&self, ctx: &mut UiContext) {
        let base = if self.dark_mode {
            ZTheme::obsidian_dark()
        } else {
            ZTheme::clean_light()
        };
        ctx.theme = base
            .with_density(self.density)
            .with_accent(self.accent.color(self.dark_mode));
    }

    pub fn density_index(&self) -> usize {
        match self.density {
            Density::Compact => 0,
            Density::Standard => 1,
            Density::Comfortable => 2,
        }
    }

    pub fn region_label(&self) -> &'static str {
        match self.region_idx {
            0 => "ap-southeast-1 (VN)",
            1 => "ap-northeast-1 (JP)",
            _ => "eu-central-1 (DE)",
        }
    }

    pub fn any_input_focused(&self) -> bool {
        self.search_input.focused
            || self.styled_input.focused
            || self.password_input.focused
            || self.code_editor.focused
            || self.grid_search.focused
    }

    pub fn clear_text_focus(&mut self) {
        self.search_input.set_focused(false);
        self.styled_input.set_focused(false);
        self.password_input.set_focused(false);
        self.code_editor.set_focused(false);
        self.grid_search.set_focused(false);
    }

    pub fn rebuild_grid_filter(&mut self) {
        let q = self.grid_search.value.trim().to_ascii_lowercase();
        self.filtered_indices.clear();
        if q.is_empty() {
            self.filtered_indices.extend(0..self.grid_rows.len());
        } else {
            for (i, r) in self.grid_rows.iter().enumerate() {
                if r.sku.to_ascii_lowercase().contains(&q)
                    || r.name.to_ascii_lowercase().contains(&q)
                    || r.zone.to_ascii_lowercase().contains(&q)
                {
                    self.filtered_indices.push(i);
                }
            }
        }
        self.apply_grid_sort();
        self.scroll_row = 0;
    }

    pub fn toggle_sort(&mut self, col_idx: usize) {
        let next_dir = match self.sort_col {
            Some((c, SortDirection::Asc)) if c == col_idx => SortDirection::Desc,
            _ => SortDirection::Asc,
        };
        self.sort_col = Some((col_idx, next_dir));
        self.apply_grid_sort();
    }

    fn apply_grid_sort(&mut self) {
        let Some((col_idx, dir)) = self.sort_col else {
            return;
        };
        let rows = &self.grid_rows;
        self.filtered_indices.sort_by(|&a, &b| {
            let ord = match col_idx {
                0 => rows[a].sku.cmp(&rows[b].sku),
                3 => rows[a]
                    .load_pct
                    .partial_cmp(&rows[b].load_pct)
                    .unwrap_or(std::cmp::Ordering::Equal),
                4 => rows[a]
                    .latency_ms
                    .partial_cmp(&rows[b].latency_ms)
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a.cmp(&b),
            };
            match dir {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            }
        });
    }
}
