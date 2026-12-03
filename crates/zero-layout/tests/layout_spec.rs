use zero_layout::{
    Align, Avail, Display, Edges, FlexDir, FlexWrap, Justify, LayoutRect, LayoutStyle, LayoutTree,
    Length, NodeId, Overflow, Position, Size,
};

#[derive(Clone)]
struct NodeSpec {
    label: String,
    style: LayoutStyle,
    text: Option<(String, f32, bool)>,
    children: Vec<NodeSpec>,
}

impl NodeSpec {
    fn box_node(label: &str, style: LayoutStyle) -> Self {
        Self {
            label: label.to_string(),
            style,
            text: None,
            children: Vec::new(),
        }
    }

    fn text_node(label: &str, txt: &str, font_size: f32, mono: bool, mut style: LayoutStyle) -> Self {
        style.flex_shrink = 0.0;
        Self {
            label: label.to_string(),
            style,
            text: Some((txt.to_string(), font_size, mono)),
            children: Vec::new(),
        }
    }

    fn with_children(mut self, children: Vec<NodeSpec>) -> Self {
        self.children = children;
        self
    }
}

fn measure_text_mock(txt: &str, font_size: f32, mono: bool, max_width: Option<f32>) -> (f32, f32) {
    let char_w = if mono { font_size * 0.6 } else { font_size * 0.55 };
    let raw_w = (txt.chars().count() as f32 * char_w).max(1.0);
    let line_h = (font_size * 1.35).ceil();
    match max_width {
        Some(mw) if raw_w > mw && mw > 1.0 => {
            let lines = (raw_w / mw.max(char_w)).ceil();
            (mw.min(raw_w), lines * line_h)
        }
        _ => (raw_w, line_h),
    }
}

type NodeEntry = (String, NodeId, Option<(String, f32, bool)>);

fn build_tree(tree: &mut LayoutTree, spec: &NodeSpec, map: &mut Vec<NodeEntry>) -> NodeId {
    let id = tree.new_leaf(spec.style);
    map.push((spec.label.clone(), id, spec.text.clone()));
    if !spec.children.is_empty() {
        let kids: Vec<NodeId> = spec.children.iter().map(|c| build_tree(tree, c, map)).collect();
        tree.set_children(id, &kids);
    }
    id
}

fn solve_spec(spec: &NodeSpec, vw: f32, vh: f32) -> (LayoutTree, Vec<(String, NodeId)>) {
    let mut tree = LayoutTree::new();
    let mut map = Vec::new();
    let root = build_tree(&mut tree, spec, &mut map);
    let mut texts: Vec<Option<(String, f32, bool)>> = vec![None; map.len()];
    for (_, id, txt) in &map {
        texts[id.0 as usize] = txt.clone();
    }
    tree.compute_layout(root, vw, vh, &mut |nid, kw, kh, aw, _ah| {
        if let (Some(w), Some(h)) = (kw, kh) {
            return Size { w, h };
        }
        let Some(Some((txt, fs, mono))) = texts.get(nid.0 as usize) else {
            return Size::ZERO;
        };
        let max_w = match (kw, aw) {
            (Some(w), _) => Some(w),
            (None, Avail::Definite(w)) => Some(w),
            _ => None,
        };
        let (mw, mh) = measure_text_mock(txt, *fs, *mono, max_w);
        Size {
            w: kw.unwrap_or(mw),
            h: kh.unwrap_or(mh),
        }
    });
    let labels = map.into_iter().map(|(l, id, _)| (l, id)).collect();
    (tree, labels)
}

fn rect_of(tree: &LayoutTree, labels: &[(String, NodeId)], label: &str) -> LayoutRect {
    let id = labels.iter().find(|(l, _)| l == label).unwrap().1;
    tree.local_rect(id)
}

fn assert_rect_eq(actual: LayoutRect, ex: (f32, f32, f32, f32), label: &str) {
    assert!(
        (actual.x - ex.0).abs() <= 0.5
            && (actual.y - ex.1).abs() <= 0.5
            && (actual.w - ex.2).abs() <= 0.5
            && (actual.h - ex.3).abs() <= 0.5,
        "[{label}] expected {ex:?}, got ({}, {}, {}, {})",
        actual.x,
        actual.y,
        actual.w,
        actual.h
    );
}

#[test]
fn spec_01_row_flex_grow_weights_and_partial_sum() {
    let spec = NodeSpec::box_node(
        "root",
        LayoutStyle {
            direction: FlexDir::Column,
            width: Length::Px(400.0),
            height: Length::Px(120.0),
            padding: Edges::all(10.0),
            gap: 8.0,
            ..Default::default()
        },
    )
    .with_children(vec![
        NodeSpec::box_node(
            "weighted_row",
            LayoutStyle {
                direction: FlexDir::Row,
                width: Length::Percent(1.0),
                height: Length::Px(30.0),
                gap: 10.0,
                ..Default::default()
            },
        )
        .with_children(vec![
            NodeSpec::box_node("g1", LayoutStyle { flex_grow: 1.0, height: Length::Px(30.0), ..Default::default() }),
            NodeSpec::box_node("g2", LayoutStyle { flex_grow: 2.0, height: Length::Px(30.0), ..Default::default() }),
        ]),
        NodeSpec::box_node(
            "progress_row",
            LayoutStyle {
                direction: FlexDir::Row,
                width: Length::Percent(1.0),
                height: Length::Px(8.0),
                ..Default::default()
            },
        )
        .with_children(vec![
            NodeSpec::box_node("fill_35", LayoutStyle { flex_grow: 0.35, height: Length::Px(8.0), ..Default::default() }),
        ]),
    ]);
    let (tree, labels) = solve_spec(&spec, 400.0, 120.0);
    // Inner width = 380, gap = 10 -> 370 / 3 = 123.33 / 246.67
    assert_rect_eq(rect_of(&tree, &labels, "g1"), (0.0, 0.0, 123.0, 30.0), "g1");
    assert_rect_eq(rect_of(&tree, &labels, "g2"), (133.0, 0.0, 247.0, 30.0), "g2");
    // Partial grow 0.35 * 380 = 133.0
    assert_rect_eq(rect_of(&tree, &labels, "fill_35"), (0.0, 0.0, 133.0, 8.0), "fill_35");
}

#[test]
fn spec_02_flex_shrink_and_min_w_zero_hidden() {
    let spec = NodeSpec::box_node(
        "row",
        LayoutStyle {
            direction: FlexDir::Row,
            width: Length::Px(300.0),
            height: Length::Px(60.0),
            padding: Edges::xy(8.0, 4.0),
            gap: 6.0,
            ..Default::default()
        },
    )
    .with_children(vec![
        NodeSpec::box_node(
            "fixed_left",
            LayoutStyle {
                width: Length::Px(110.0),
                height: Length::Px(40.0),
                flex_shrink: 0.0,
                ..Default::default()
            },
        ),
        NodeSpec::box_node(
            "flex_cell_clipped",
            LayoutStyle {
                direction: FlexDir::Row,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: Length::Px(0.0),
                overflow: Overflow::Hidden,
                ..Default::default()
            },
        )
        .with_children(vec![NodeSpec::text_node(
            "long_txt",
            "VeryLongProductTitleThatExceedsAvailableColumnWidth",
            13.0,
            false,
            LayoutStyle::default(),
        )]),
        NodeSpec::box_node(
            "shrinkable_box",
            LayoutStyle {
                width: Length::Px(250.0),
                height: Length::Px(40.0),
                flex_shrink: 1.0,
                ..Default::default()
            },
        ),
    ]);
    let (tree, labels) = solve_spec(&spec, 300.0, 60.0);
    assert_rect_eq(rect_of(&tree, &labels, "fixed_left"), (8.0, 4.0, 110.0, 40.0), "fixed_left");
    assert_rect_eq(rect_of(&tree, &labels, "flex_cell_clipped"), (124.0, 4.0, 96.0, 52.0), "flex_cell_clipped");
    assert_rect_eq(rect_of(&tree, &labels, "shrinkable_box"), (226.0, 4.0, 66.0, 40.0), "shrinkable_box");
}

#[test]
fn spec_03_flex_wrap_with_gaps_and_margins() {
    let mut kids = Vec::new();
    for i in 0..7 {
        kids.push(NodeSpec::box_node(
            &format!("chip_{i}"),
            LayoutStyle {
                width: Length::Px(65.0 + (i as f32) * 5.0),
                height: Length::Px(24.0),
                flex_shrink: 0.0,
                margin: Edges::xy(2.0, 3.0),
                ..Default::default()
            },
        ));
    }
    let spec = NodeSpec::box_node(
        "wrap_box",
        LayoutStyle {
            direction: FlexDir::Row,
            flex_wrap: FlexWrap::Wrap,
            width: Length::Px(260.0),
            padding: Edges::all(8.0),
            col_gap: Some(6.0),
            row_gap: Some(10.0),
            align_items: Align::Center,
            ..Default::default()
        },
    )
    .with_children(kids);
    let (tree, labels) = solve_spec(&spec, 400.0, 400.0);
    // 260 - 16 = 244 inner; chip_0 (69) + 6 + chip_1 (74) + 6 + chip_2 (79) = 234 <= 244, chip_3 wraps.
    assert_rect_eq(rect_of(&tree, &labels, "chip_0"), (10.0, 11.0, 65.0, 24.0), "chip_0");
    assert_rect_eq(rect_of(&tree, &labels, "chip_2"), (165.0, 11.0, 75.0, 24.0), "chip_2");
    assert_rect_eq(rect_of(&tree, &labels, "chip_3"), (10.0, 51.0, 80.0, 24.0), "chip_3");
}

#[test]
fn spec_04_grid_columns_and_unequal_heights() {
    let mut children = Vec::new();
    for i in 0..5 {
        children.push(NodeSpec::box_node(
            &format!("cell_{i}"),
            LayoutStyle {
                height: Length::Px(24.0 + (i % 3) as f32 * 12.0),
                margin: Edges::all(2.0),
                ..Default::default()
            },
        ));
    }
    let spec = NodeSpec::box_node(
        "grid",
        LayoutStyle {
            display: Display::Grid,
            grid_cols: 3,
            width: Length::Px(350.0),
            padding: Edges::all(12.0),
            col_gap: Some(10.0),
            row_gap: Some(8.0),
            ..Default::default()
        },
    )
    .with_children(children);
    let (tree, labels) = solve_spec(&spec, 400.0, 400.0);
    // (350 - 24 - 20) / 3 = 102.0 per col; minus 4 margin = 98.0
    assert_rect_eq(rect_of(&tree, &labels, "cell_0"), (14.0, 14.0, 98.0, 24.0), "cell_0");
    assert_rect_eq(rect_of(&tree, &labels, "cell_1"), (126.0, 14.0, 98.0, 36.0), "cell_1");
    assert_rect_eq(rect_of(&tree, &labels, "cell_2"), (238.0, 14.0, 98.0, 48.0), "cell_2");
    // Row 1 max height = 48 + 4 = 52; row 2 y = 12 + 52 + 8 + 2 = 74
    assert_rect_eq(rect_of(&tree, &labels, "cell_3"), (14.0, 74.0, 98.0, 24.0), "cell_3");
}

#[test]
fn spec_05_absolute_insets_stretch_and_modal_centering() {
    let spec = NodeSpec::box_node(
        "viewport",
        LayoutStyle {
            direction: FlexDir::Column,
            width: Length::Percent(1.0),
            height: Length::Percent(1.0),
            ..Default::default()
        },
    )
    .with_children(vec![
        NodeSpec::box_node(
            "abs_stretch",
            LayoutStyle {
                position: Position::Absolute,
                inset_top: Some(12.0),
                inset_left: Some(24.0),
                inset_right: Some(24.0),
                height: Length::Px(32.0),
                ..Default::default()
            },
        ),
        NodeSpec::box_node(
            "abs_br",
            LayoutStyle {
                position: Position::Absolute,
                inset_bottom: Some(16.0),
                inset_right: Some(20.0),
                width: Length::Px(120.0),
                height: Length::Px(44.0),
                ..Default::default()
            },
        ),
        NodeSpec::box_node(
            "modal_backdrop",
            LayoutStyle {
                position: Position::Absolute,
                inset_top: Some(0.0),
                inset_left: Some(0.0),
                width: Length::Percent(1.0),
                height: Length::Percent(1.0),
                align_items: Align::Center,
                justify_content: Justify::Center,
                ..Default::default()
            },
        )
        .with_children(vec![NodeSpec::box_node(
            "dialog",
            LayoutStyle {
                width: Length::Px(440.0),
                height: Length::Px(200.0),
                ..Default::default()
            },
        )]),
    ]);
    let (tree, labels) = solve_spec(&spec, 1280.0, 800.0);
    assert_rect_eq(rect_of(&tree, &labels, "abs_stretch"), (24.0, 12.0, 1232.0, 32.0), "abs_stretch");
    assert_rect_eq(rect_of(&tree, &labels, "abs_br"), (1140.0, 740.0, 120.0, 44.0), "abs_br");
    assert_rect_eq(rect_of(&tree, &labels, "dialog"), (420.0, 300.0, 440.0, 200.0), "dialog");
}

#[test]
fn spec_06_aspect_ratio_min_max_clamping_and_subtree_relayout() {
    let make_tree = |inner_w: f32| {
        NodeSpec::box_node(
            "root",
            LayoutStyle {
                direction: FlexDir::Column,
                width: Length::Px(400.0),
                height: Length::Px(300.0),
                padding: Edges::all(10.0),
                gap: 10.0,
                ..Default::default()
            },
        )
        .with_children(vec![
            NodeSpec::box_node(
                "ar",
                LayoutStyle {
                    width: Length::Px(160.0),
                    aspect_ratio: Some(2.0),
                    ..Default::default()
                },
            ),
            NodeSpec::box_node(
                "boundary",
                LayoutStyle {
                    direction: FlexDir::Row,
                    width: Length::Px(240.0),
                    height: Length::Px(40.0),
                    padding: Edges::all(4.0),
                    gap: 6.0,
                    ..Default::default()
                },
            )
            .with_children(vec![
                NodeSpec::box_node(
                    "bar",
                    LayoutStyle {
                        width: Length::Px(inner_w),
                        height: Length::Percent(1.0),
                        ..Default::default()
                    },
                ),
                NodeSpec::box_node(
                    "rest",
                    LayoutStyle {
                        flex_grow: 1.0,
                        min_width: Length::Px(40.0),
                        max_width: Length::Px(100.0),
                        height: Length::Percent(1.0),
                        ..Default::default()
                    },
                ),
            ]),
        ])
    };

    let (mut tree, labels) = solve_spec(&make_tree(60.0), 400.0, 300.0);
    assert_rect_eq(rect_of(&tree, &labels, "ar"), (10.0, 10.0, 160.0, 80.0), "ar");
    let b_id = labels.iter().find(|(l, _)| l == "boundary").unwrap().1;
    let bar_id = labels.iter().find(|(l, _)| l == "bar").unwrap().1;
    let b_before = tree.local_rect(b_id);
    assert_rect_eq(b_before, (10.0, 100.0, 240.0, 40.0), "boundary_before");

    let mut st = tree.style(bar_id);
    st.width = Length::Px(160.0);
    tree.set_style(bar_id, st);
    tree.compute_subtree(b_id, b_before.w, b_before.h, &mut |_, _, _, _, _| Size::ZERO);

    assert_rect_eq(tree.local_rect(b_id), (10.0, 100.0, 240.0, 40.0), "boundary_preserved");
    assert_rect_eq(rect_of(&tree, &labels, "bar"), (4.0, 4.0, 160.0, 32.0), "bar_after");
    assert_rect_eq(rect_of(&tree, &labels, "rest"), (170.0, 4.0, 66.0, 32.0), "rest_after");
}
