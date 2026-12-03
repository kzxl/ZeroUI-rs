use crate::state::{
    ShowcaseApp, ACT_GRID_CLEAR, ACT_GRID_PAGE_DN, ACT_GRID_PAGE_UP, ACT_GRID_ROW_BASE,
    ACT_GRID_SCROLL_TRACK, ACT_GRID_SEARCH, ACT_PAGE_HERO, ACT_SORT_LATENCY, ACT_SORT_LOAD,
    ACT_SORT_SKU, ACT_SPLITTER_V, ACT_TREE_SELECT_BASE, ACT_TREE_TOGGLE_BASE,
};
use zero_ui::{
    col, row, spacer, text, z_breadcrumb, z_button_secondary, z_data_grid,
    z_data_grid_row_cells, z_icon, z_progress_bar, z_splitter_v, z_status_pill,
    z_text_input_styled, z_tree_view_custom, DataGridColumn, DataGridConfig, Element, InputStyle,
    StatusTone, TextAlign, TreeNodeItem, UiContext, ZCard, ZIcon,
};

pub fn view(app: &ShowcaseApp, ctx: &UiContext) -> Element {
    let t = &ctx.theme;

    let toolbar = row()
        .w_full()
        .gap(10.0)
        .items_center()
        .child(z_breadcrumb(
            &[
                ("ZeroUI", Some(ACT_PAGE_HERO)),
                ("10k Virtual DataGrid & TreeView", None),
            ],
            t,
        ))
        .child(spacer())
        .child(
            z_text_input_styled(
                &app.grid_search,
                "Filter SKU, module, or zone...",
                ACT_GRID_SEARCH,
                Some(z_icon(ZIcon::Search, 12.0, t.text_muted)),
                None,
                &InputStyle::standard(t),
                t,
            )
            .w(260.0),
        )
        .child(z_button_secondary("Clear", ACT_GRID_CLEAR, t))
        .child(z_status_pill(
            &format!("{} rows", app.filtered_indices.len()),
            StatusTone::Info,
            t,
        ))
        .child(z_button_secondary("Page Up", ACT_GRID_PAGE_UP, t))
        .child(z_button_secondary("Page Down", ACT_GRID_PAGE_DN, t));

    let mut tree_items = Vec::new();
    tree_items.push(TreeNodeItem {
        label: "ZeroUniverse Cluster",
        depth: 0,
        expanded: app.tree_expanded[0],
        has_children: true,
        selected: app.tree_selected == 0,
        badge: Some("10k"),
        toggle_action: Some(ACT_TREE_TOGGLE_BASE),
        select_action: ACT_TREE_SELECT_BASE,
    });
    if app.tree_expanded[0] {
        tree_items.push(TreeNodeItem {
            label: "HCM-FAB1 Motion Bus",
            depth: 1,
            expanded: app.tree_expanded[1],
            has_children: true,
            selected: app.tree_selected == 1,
            badge: Some("3"),
            toggle_action: Some(ACT_TREE_TOGGLE_BASE + 1),
            select_action: ACT_TREE_SELECT_BASE + 1,
        });
        if app.tree_expanded[1] {
            tree_items.push(TreeNodeItem {
                label: "ZeroDrive Servo X",
                depth: 2,
                expanded: false,
                has_children: false,
                selected: app.tree_selected == 2,
                badge: Some("1kHz"),
                toggle_action: None,
                select_action: ACT_TREE_SELECT_BASE + 2,
            });
            tree_items.push(TreeNodeItem {
                label: "EtherCAT I/O Rack",
                depth: 2,
                expanded: false,
                has_children: false,
                selected: app.tree_selected == 3,
                badge: Some("0.14ms"),
                toggle_action: None,
                select_action: ACT_TREE_SELECT_BASE + 3,
            });
            tree_items.push(TreeNodeItem {
                label: "LineScan Camera",
                depth: 2,
                expanded: false,
                has_children: false,
                selected: app.tree_selected == 4,
                badge: Some("AVX2"),
                toggle_action: None,
                select_action: ACT_TREE_SELECT_BASE + 4,
            });
        }
        tree_items.push(TreeNodeItem {
            label: "HN-CORE2 Edge PLC",
            depth: 1,
            expanded: app.tree_expanded[2],
            has_children: true,
            selected: app.tree_selected == 5,
            badge: Some("2"),
            toggle_action: Some(ACT_TREE_TOGGLE_BASE + 2),
            select_action: ACT_TREE_SELECT_BASE + 5,
        });
        if app.tree_expanded[2] {
            tree_items.push(TreeNodeItem {
                label: "Safety Relay Node",
                depth: 2,
                expanded: false,
                has_children: false,
                selected: app.tree_selected == 6,
                badge: Some("OK"),
                toggle_action: None,
                select_action: ACT_TREE_SELECT_BASE + 6,
            });
            tree_items.push(TreeNodeItem {
                label: "PowerBus PDU-A",
                depth: 2,
                expanded: false,
                has_children: false,
                selected: app.tree_selected == 7,
                badge: Some("98%"),
                toggle_action: None,
                select_action: ACT_TREE_SELECT_BASE + 7,
            });
        }
    }

    let tree_card = ZCard::new(t)
        .title("Hardware Tree")
        .subtitle("z_tree_view_custom + z_splitter_v")
        .child(z_tree_view_custom(&tree_items, t, |item| {
            let icon = if item.has_children {
                ZIcon::Folder
            } else {
                ZIcon::Settings
            };
            let mut r = row()
                .flex_1()
                .min_w(0.0)
                .gap(6.0)
                .items_center()
                .child(z_icon(
                    icon,
                    12.0,
                    if item.selected {
                        t.primary_accent
                    } else {
                        t.text_muted
                    },
                ))
                .child(
                    text(item.label)
                        .font_size(12.0)
                        .flex_1()
                        .truncate()
                        .when(item.selected, |el| el.bold().color(t.primary_accent))
                        .when(!item.selected, |el| el.color(t.text_primary)),
                );
            if let Some(b) = item.badge {
                r = r.child(text(b).font_size(10.5).mono().color(t.text_muted));
            }
            r
        }))
        .build()
        .w(app.splitter_w)
        .h_full()
        .no_shrink();

    let cols = [
        DataGridColumn {
            title: "SKU",
            width: Some(100.0),
            mono: true,
            align: TextAlign::Left,
            sort_action: Some(ACT_SORT_SKU),
        },
        DataGridColumn {
            title: "Device Module",
            width: None,
            mono: false,
            align: TextAlign::Left,
            sort_action: None,
        },
        DataGridColumn {
            title: "Zone",
            width: Some(92.0),
            mono: true,
            align: TextAlign::Left,
            sort_action: None,
        },
        DataGridColumn {
            title: "Load",
            width: Some(130.0),
            mono: true,
            align: TextAlign::Left,
            sort_action: Some(ACT_SORT_LOAD),
        },
        DataGridColumn {
            title: "Latency",
            width: Some(86.0),
            mono: true,
            align: TextAlign::Right,
            sort_action: Some(ACT_SORT_LATENCY),
        },
        DataGridColumn {
            title: "Status",
            width: Some(84.0),
            mono: true,
            align: TextAlign::Center,
            sort_action: None,
        },
    ];

    let row_h = 28.0;
    let avail_h = (ctx.window_size.1 - 222.0).max(160.0);
    let visible_rows = ((avail_h / row_h).floor() as usize).clamp(6, 24);

    let grid_cfg = DataGridConfig {
        total_rows: app.filtered_indices.len(),
        scroll_row: app.scroll_row,
        visible_rows,
        row_height: row_h,
        sort_col: app.sort_col,
        zebra: true,
        scroll_track_action: Some(ACT_GRID_SCROLL_TRACK),
    };

    let grid = z_data_grid(&cols, &grid_cfg, t, |vis_idx, striped| {
        let orig = app.filtered_indices[vis_idx];
        let r = &app.grid_rows[orig];
        let sel = vis_idx == app.selected_row;
        z_data_grid_row_cells(
            &cols,
            striped,
            sel,
            row_h,
            Some(ACT_GRID_ROW_BASE + vis_idx as u64),
            t,
            |ci, _| match ci {
                0 => text(&r.sku)
                    .font_size(11.5)
                    .mono()
                    .color(if sel { t.primary_accent } else { t.text_primary }),
                1 => text(&r.name)
                    .font_size(12.0)
                    .w_full()
                    .truncate()
                    .color(t.text_primary),
                2 => text(r.zone).font_size(11.5).mono().color(t.text_secondary),
                3 => z_progress_bar("", r.load_pct / 100.0, r.status, t),
                4 => text(&r.latency_label)
                    .font_size(11.5)
                    .mono()
                    .w_full()
                    .text_right()
                    .color(t.text_secondary),
                _ => z_status_pill(r.status_label, r.status, t),
            },
        )
    });

    col()
        .fill()
        .gap(10.0)
        .child(toolbar)
        .child(
            row()
                .w_full()
                .flex_1()
                .gap(4.0)
                .clip()
                .child(tree_card)
                .child(z_splitter_v(ACT_SPLITTER_V, t))
                .child(col().flex_1().h_full().min_w(0.0).min_h(0.0).child(grid)),
        )
}
