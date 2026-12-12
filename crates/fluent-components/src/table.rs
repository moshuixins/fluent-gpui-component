//! Fluent 2 表格 / 数据网格。
//!
//! 语义结构复用 gpui-base 的 [`BaseTable`](fluent_base::BaseTable)/
//! `TableHeader`/`TableBody`/`TableRow`/`TableHead`/`TableCell`
//! (role=table/rowgroup/row/columnheader/cell、行/列索引、aria 行列数)。
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `selection_mode` | none(默认)/ single / multiselect |
//! | `selected_rows` / `default_selected_rows` | 受控 / 非受控选中 |
//! | `sort_state` / `default_sort_state` | 受控 / 非受控排序 |
//! | `on_selection_change` / `on_sort_change` | 选择 / 排序变化 |
//! | `resizable_columns` / `reorderable_columns` | 拖拽列右缘调整宽度 / 拖拽表头重排 |
//! | `on_column_resize` / `on_column_reorder` | 列宽 / 列顺序变化回调 |
//! | `size` | small(行高 32)/ medium(44) |
//! | `height` | 表格视口高度(默认 320) |
//!
//! 表头 `NeutralBackground2` 语义(透明) + 1px 底边、`Foreground2` semibold;
//! 行 hover/pressed 中性底色,选中行 `NeutralBackground1Selected` + 左侧 3px
//! 品牌条;多选时首列是 16px 复选框(表头全选/半选)。
//!
//! 排序是受控模型:点击可排序列只上报下一个 `TableSort`,不自动重排行;
//! 调用方按回调重排后传入。多选行点击切换选中,单选行点击选中该行。
//! 整表是一个 Tab 停靠点,Up/Down/Home/End 移动活动行,Enter/Space 切换。

use fluent_base::{
    ActiveTheme, BaseTable, BaseTableBody, BaseTableCell, BaseTableHead, BaseTableHeader,
    BaseTableRow, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::icon::{Icon, IconName};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// 选中模式。对应 DataGrid 的 `selectionMode`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TableSelectionMode {
    #[default]
    None,
    Single,
    Multiselect,
}

/// 尺寸。对应 DataGrid 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TableSize {
    Small,
    #[default]
    Medium,
}

impl TableSize {
    fn row_height(self) -> f32 {
        match self {
            TableSize::Small => 32.0,
            TableSize::Medium => 44.0,
        }
    }

    fn header_text(self) -> TextRole {
        match self {
            TableSize::Small => TextRole::Caption1Strong,
            TableSize::Medium => TextRole::Body1Strong,
        }
    }

    fn cell_text(self) -> TextRole {
        match self {
            TableSize::Small => TextRole::Caption1,
            TableSize::Medium => TextRole::Body1,
        }
    }
}

/// 排序方向。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TableSortDirection {
    Ascending,
    Descending,
}

/// 当前排序列与方向。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: SharedString,
    pub direction: TableSortDirection,
}

/// 一列。
#[derive(Clone)]
pub struct TableColumn {
    id: SharedString,
    header: SharedString,
    width: Option<f32>,
    sortable: bool,
}

impl TableColumn {
    pub fn new(id: impl Into<SharedString>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            width: None,
            sortable: false,
        }
    }

    /// 固定列宽;不设则按 flex 均分。
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// 一行。
pub struct TableRow {
    id: SharedString,
    cells: Vec<AnyElement>,
    disabled: bool,
}

impl TableRow {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            cells: Vec::new(),
            disabled: false,
        }
    }

    pub fn cell(mut self, cell: impl IntoElement) -> Self {
        self.cells.push(cell.into_any_element());
        self
    }

    pub fn cells(mut self, cells: impl IntoIterator<Item = AnyElement>) -> Self {
        self.cells.extend(cells);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type SelectionHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(Option<TableSort>, &mut Window, &mut App)>;
type ColumnResizeHandler = Rc<dyn Fn(&SharedString, f32, &mut Window, &mut App)>;
type ColumnReorderHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ToggleRow = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type CycleSort = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
struct ColumnResizeDrag {
    column: usize,
    start_x: f32,
    start_width: f32,
}

#[derive(Clone, Copy)]
struct ColumnReorderDrag {
    column: usize,
    start_x: f32,
    moved: bool,
}

struct TableState {
    selected: Vec<SharedString>,
    active: Option<usize>,
    sort: Option<TableSort>,
    /// 每列宽度(按原始列索引);`None` 表示 flex 均分。
    widths: Vec<Option<f32>>,
    /// 渲染顺序:位置 -> 原始列索引。
    order: Vec<usize>,
    resizing: Option<ColumnResizeDrag>,
    reordering: Option<ColumnReorderDrag>,
    /// 拖拽重排后的 click 不应触发排序。
    suppress_sort: bool,
}

fn next_sort(current: Option<&TableSort>, column: &SharedString) -> Option<TableSort> {
    match current {
        Some(sort) if &sort.column == column => match sort.direction {
            TableSortDirection::Ascending => Some(TableSort {
                column: column.clone(),
                direction: TableSortDirection::Descending,
            }),
            TableSortDirection::Descending => None,
        },
        _ => Some(TableSort {
            column: column.clone(),
            direction: TableSortDirection::Ascending,
        }),
    }
}

fn checkbox(theme: &Theme, checked: bool, indeterminate: bool, disabled: bool) -> gpui::Div {
    let c = &theme.colors;
    let (bg, border, glyph) = if disabled {
        (
            c.neutral_background_disabled,
            c.neutral_stroke_disabled,
            c.neutral_foreground_disabled,
        )
    } else if checked || indeterminate {
        (
            c.brand_background,
            c.brand_background,
            c.neutral_foreground_on_brand,
        )
    } else {
        (c.neutral_background_1, c.neutral_stroke_accessible, c.neutral_foreground_1)
    };
    let mut box_el = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(16.0).into());
            s.size.height = Some(px(16.0).into());
            s.background = Some(bg.hsla().into());
            s.border_widths = border_refinement(1.0);
            s.border_color = Some(border.hsla());
            s.corner_radii = corners_refinement(2.0);
            s.text.color = Some(glyph.hsla());
        })
        .text_size(px(11.0))
        .line_height(gpui::relative(1.0));
    if checked {
        box_el = box_el.child(
            Icon::new(IconName::Checkmark)
                .filled(true)
                .size(12.0)
                .color(glyph),
        );
    } else if indeterminate {
        box_el = box_el.child(
            Icon::new(IconName::Subtract)
                .filled(true)
                .size(12.0)
                .color(glyph),
        );
    }
    box_el
}

/// Fluent 表格。`DataGrid` 是它的别名。
#[derive(IntoElement)]
pub struct Table {
    id: SharedString,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    selection_mode: TableSelectionMode,
    selected_rows: Option<Vec<SharedString>>,
    default_selected_rows: Vec<SharedString>,
    sort_state: Option<TableSort>,
    default_sort_state: Option<TableSort>,
    height: f32,
    size: TableSize,
    aria_label: Option<SharedString>,
    resizable_columns: bool,
    reorderable_columns: bool,
    on_selection_change: Option<SelectionHandler>,
    on_sort_change: Option<SortHandler>,
    on_column_resize: Option<ColumnResizeHandler>,
    on_column_reorder: Option<ColumnReorderHandler>,
}

impl Table {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            selection_mode: TableSelectionMode::None,
            selected_rows: None,
            default_selected_rows: Vec::new(),
            sort_state: None,
            default_sort_state: None,
            height: 320.0,
            size: TableSize::Medium,
            aria_label: None,
            resizable_columns: false,
            reorderable_columns: false,
            on_selection_change: None,
            on_sort_change: None,
            on_column_resize: None,
            on_column_reorder: None,
        }
    }

    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    pub fn selection_mode(mut self, mode: TableSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn selected_rows<I, S>(mut self, rows: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.selected_rows = Some(rows.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_selected_rows<I, S>(mut self, rows: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_selected_rows = rows.into_iter().map(Into::into).collect();
        self
    }

    pub fn sort_state(mut self, sort: TableSort) -> Self {
        self.sort_state = Some(sort);
        self
    }

    pub fn default_sort_state(mut self, sort: TableSort) -> Self {
        self.default_sort_state = Some(sort);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn size(mut self, size: TableSize) -> Self {
        self.size = size;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 允许拖拽列右缘调整宽度(对应 Fluent `resizableColumns`)。
    pub fn resizable_columns(mut self, resizable: bool) -> Self {
        self.resizable_columns = resizable;
        self
    }

    /// 允许拖拽表头调整列顺序。
    pub fn reorderable_columns(mut self, reorderable: bool) -> Self {
        self.reorderable_columns = reorderable;
        self
    }

    /// 列宽变化时回调(拖拽过程中会连续触发)。
    pub fn on_column_resize(
        mut self,
        handler: impl Fn(&SharedString, f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_resize = Some(Rc::new(handler));
        self
    }

    /// 列顺序变化时回调,参数为新顺序的列 id。
    pub fn on_column_reorder(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_reorder = Some(Rc::new(handler));
        self
    }

    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    pub fn on_sort_change(
        mut self,
        handler: impl Fn(Option<TableSort>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Rc::new(handler));
        self
    }
}

/// DataGrid 与 Table 同义。
pub type DataGrid = Table;

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let size = self.size;
        let row_height = size.row_height();
        let header_role = size.header_text().style();
        let cell_role = size.cell_text().style();
        let family = theme.font_family;
        let header_fg = c.neutral_foreground_2;
        let fg = c.neutral_foreground_1;
        let disabled_fg = c.neutral_foreground_disabled;
        let selected_bg = c.neutral_background_1_selected;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let header_bg = c.neutral_background_2;
        let divider = c.neutral_stroke_2;
        let indicator = c.compound_brand_stroke;
        let focus_color = c.stroke_focus_2;
        let mode = self.selection_mode;
        let height = self.height;

        let initial_widths: Vec<Option<f32>> =
            self.columns.iter().map(|column| column.width).collect();
        let initial_order: Vec<usize> = (0..self.columns.len()).collect();
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-table-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(TableState {
                        selected: self.default_selected_rows.clone(),
                        active: None,
                        sort: self.default_sort_state.clone(),
                        widths: initial_widths,
                        order: initial_order,
                        resizing: None,
                        reordering: None,
                        suppress_sort: false,
                    }))
                },
            )
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-table-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(true);
        let table_focused = focus.is_focused(window);
        let selected = self
            .selected_rows
            .clone()
            .unwrap_or_else(|| state.borrow().selected.clone());
        let sort = self
            .sort_state
            .clone()
            .or_else(|| state.borrow().sort.clone());
        let columns = self.columns;
        let rows = self.rows;
        {
            let mut state = state.borrow_mut();
            let active = state.active.unwrap_or(0);
            state.active = Some(if rows.is_empty() { 0 } else { active.min(rows.len() - 1) });
            if state.order.len() != columns.len() {
                state.order = (0..columns.len()).collect();
            }
            if state.widths.len() != columns.len() {
                state.widths = columns.iter().map(|column| column.width).collect();
            }
        }
        let order = state.borrow().order.clone();
        let widths = state.borrow().widths.clone();
        let column_ids: Vec<SharedString> =
            columns.iter().map(|column| column.id.clone()).collect();
        let has_selection_column = mode != TableSelectionMode::None;
        let column_offset = usize::from(has_selection_column);

        let toggle_row: ToggleRow = Rc::new({
            let state = state.clone();
            let rows_ids: Vec<SharedString> = rows.iter().map(|row| row.id.clone()).collect();
            let disabled: Vec<bool> = rows.iter().map(|row| row.disabled).collect();
            let selected = selected.clone();
            let on_selection_change = self.on_selection_change.clone();
            move |index, window, cx| {
                if disabled.get(index).copied().unwrap_or(false) || mode == TableSelectionMode::None
                {
                    return;
                }
                let Some(id) = rows_ids.get(index).cloned() else {
                    return;
                };
                {
                    let mut state = state.borrow_mut();
                    state.active = Some(index);
                }
                let mut next = selected.clone();
                match mode {
                    TableSelectionMode::Single => {
                        if next.first() == Some(&id) {
                            next.clear();
                        } else {
                            next = vec![id];
                        }
                    }
                    TableSelectionMode::Multiselect => {
                        if let Some(position) = next.iter().position(|existing| existing == &id) {
                            next.remove(position);
                        } else {
                            next.push(id);
                        }
                    }
                    TableSelectionMode::None => {}
                }
                state.borrow_mut().selected = next.clone();
                if let Some(handler) = on_selection_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            }
        });

        let select_all = {
            let state = state.clone();
            let rows_ids: Vec<SharedString> = rows
                .iter()
                .filter(|row| !row.disabled)
                .map(|row| row.id.clone())
                .collect();
            let selected = selected.clone();
            let on_selection_change = self.on_selection_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let all = !rows_ids.is_empty()
                    && rows_ids.iter().all(|id| selected.contains(id));
                let next = if all { Vec::new() } else { rows_ids.clone() };
                state.borrow_mut().selected = next.clone();
                if let Some(handler) = on_selection_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            }) as Rc<dyn Fn(&mut Window, &mut App)>
        };

        let cycle_sort: CycleSort = Rc::new({
            let state = state.clone();
            let columns_ids: Vec<SharedString> = columns.iter().map(|col| col.id.clone()).collect();
            let sort = sort.clone();
            let on_sort_change = self.on_sort_change.clone();
            move |index, window, cx| {
                if state.borrow_mut().suppress_sort {
                    state.borrow_mut().suppress_sort = false;
                    return;
                }
                let Some(column) = columns_ids.get(index).cloned() else {
                    return;
                };
                let next = next_sort(sort.as_ref(), &column);
                state.borrow_mut().sort = next.clone();
                if let Some(handler) = on_sort_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            }
        });

        // 根节点:语义 table + 焦点 + 键盘活动行。
        let table_id = self.id.clone();
        let focus_for_keys = focus.clone();
        let state_for_keys = state.clone();
        let toggle_for_keys = toggle_row.clone();
        let rows_for_keys = rows.len();
        let mut table = BaseTable::new(ElementId::Name(format!("{table_id}-table").into()))
            .row_count(rows.len())
            .column_count(columns.len() + column_offset)
            .when_some(self.aria_label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .track_focus(&focus)
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                focus_for_keys.focus(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if rows_for_keys == 0 {
                    return;
                }
                let key = event.keystroke.key.as_str();
                let active = state_for_keys.borrow().active.unwrap_or(0);
                match key {
                    "down" => {
                        state_for_keys.borrow_mut().active =
                            Some((active + 1).min(rows_for_keys - 1));
                        window.prevent_default();
                        window.refresh();
                    }
                    "up" => {
                        state_for_keys.borrow_mut().active = Some(active.saturating_sub(1));
                        window.prevent_default();
                        window.refresh();
                    }
                    "home" => {
                        state_for_keys.borrow_mut().active = Some(0);
                        window.prevent_default();
                        window.refresh();
                    }
                    "end" => {
                        state_for_keys.borrow_mut().active = Some(rows_for_keys - 1);
                        window.prevent_default();
                        window.refresh();
                    }
                    "enter" | "space" => {
                        toggle_for_keys(active, window, cx);
                        window.prevent_default();
                    }
                    _ => {}
                }
            })
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.size.width = Some(gpui::relative(1.0).into());
                s.corner_radii = corners_refinement(4.0);
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(divider.hsla());
            })
            .flex()
            .flex_col();

        // 表头
        let mut header_row = BaseTableRow::new(
            ElementId::Name(format!("{table_id}-header-row").into()),
            1,
        )
        .flex()
        .items_center()
        .style_with(move |s| {
            s.size.height = Some(px(row_height).into());
            s.background = Some(header_bg.hsla().into());
            s.border_widths.bottom = Some(px(1.0).into());
            s.border_color = Some(divider.hsla());
        });

        if has_selection_column {
            let select_all = select_all.clone();
            let all_selected = !rows.is_empty()
                && rows.iter().all(|row| selected.contains(&row.id));
            let some_selected = rows.iter().any(|row| selected.contains(&row.id));
            let mut head = BaseTableHead::new(
                ElementId::Name(format!("{table_id}-select-all").into()),
                1,
            )
            .flex()
            .items_center()
            .justify_center()
            .style_with(|s| {
                s.size.width = Some(px(36.0).into());
                s.size.height = Some(px(row_height).into());
            });
            if mode == TableSelectionMode::Multiselect {
                head = head.child(
                    div()
                        .id(ElementId::Name(format!("{table_id}-select-all-box").into()))
                        .role(Role::CheckBox)
                        .aria_label("Select all rows")
                        .cursor_pointer()
                        .track_focus(&focus)
                        .on_click(move |_, window, cx| select_all(window, cx))
                        .child(checkbox(&theme, all_selected, some_selected && !all_selected, false)),
                );
            }
            header_row = header_row.child(head);
        }

        let measured_widths: Rc<RefCell<Vec<f32>>> =
            Rc::new(RefCell::new(vec![0.0; columns.len()]));
        let header_centers: Rc<RefCell<Vec<f32>>> =
            Rc::new(RefCell::new(vec![0.0; columns.len()]));
        for (render_index, &column_index) in order.iter().enumerate() {
            let column = &columns[column_index];
            let column_id = column.id.clone();
            let width = widths.get(column_index).copied().flatten();
            let sortable = column.sortable;
            let direction = sort
                .as_ref()
                .filter(|sort| sort.column == column_id)
                .map(|sort| sort.direction);
            let arrow = match direction {
                Some(TableSortDirection::Ascending) => "▲",
                Some(TableSortDirection::Descending) => "▼",
                None => "",
            };
            let debug_head = column_id.clone();
            let mut head = BaseTableHead::new(
                ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                    format!("head-{column_id}").into(),
                ),
                render_index + 1 + column_offset,
            )
            .debug_selector(move || format!("table-head-{debug_head}"))
            .relative()
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(row_height).into());
                s.padding = padding_refinement(0.0, 12.0);
                if let Some(width) = width {
                    s.size.width = Some(px(width).into());
                } else {
                    s.flex_grow = Some(1.0);
                }
            });
            let reorder_enabled = self.reorderable_columns;
            let state_for_head = state.clone();
            head = head.on_mouse_down(MouseButton::Left, move |event, _, _| {
                if !reorder_enabled {
                    return;
                }
                let mut state = state_for_head.borrow_mut();
                state.reordering = Some(ColumnReorderDrag {
                    column: column_index,
                    start_x: event.position.x.as_f32(),
                    moved: false,
                });
                state.suppress_sort = false;
            });

            let mut content = div()
                .flex()
                .items_center()
                .style_with(|s| s.gap = gap_refinement(4.0, 0.0))
                .font_family(family)
                .text_size(px(header_role.size()))
                .line_height(px(header_role.line_height()))
                .font_weight(gpui::FontWeight::from(
                    header_role.weight.value() as f32,
                ))
                .text_color(header_fg.hsla());
            if sortable {
                let head_focus = window
                    .use_keyed_state(
                        ElementId::NamedChild(
                            Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                            format!("head-focus-{column_index}").into(),
                        ),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
                    .tab_stop(true);
                let cycle_sort = cycle_sort.clone();
                content = content.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                            format!("sort-{column_index}").into(),
                        ))
                        .debug_selector(|| "table-sort-header".into())
                        .role(Role::Button)
                        .aria_label(column.header.clone())
                        .flex()
                        .items_center()
                        .style_with(|s| s.gap = gap_refinement(4.0, 0.0))
                        .cursor_pointer()
                        .track_focus(&head_focus)
                        .hover(move |mut s| {
                            s.text.color = Some(fg.hsla());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(1.5),
                                inset: true,
                            }]);
                            s
                        })
                        .on_click(move |_, window, cx| {
                            cycle_sort(column_index, window, cx)
                        })
                        .child(column.header.clone())
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(10.0))
                                .line_height(gpui::relative(1.0))
                                .child(arrow),
                        ),
                );
            } else {
                content = content.child(column.header.clone());
            }

            // 用 flex:1 的内容探针记录当前列宽(内容宽 + 左右 12px padding)
            // 与中心点,供拖拽调整宽度/重排时使用。
            let measured = measured_widths.clone();
            let centers = header_centers.clone();
            let content = div()
                .flex_1()
                .flex()
                .items_center()
                .on_children_prepainted(move |bounds, _, _| {
                    if let Some(bounds) = bounds.first() {
                        measured.borrow_mut()[column_index] =
                            bounds.size.width.as_f32() + 24.0;
                        centers.borrow_mut()[column_index] =
                            bounds.center().x.as_f32();
                    }
                })
                .child(content.flex_1());
            head = head.child(content);

            if self.resizable_columns {
                let handle_id = column_id.clone();
                let state_for_handle = state.clone();
                let measured_for_handle = measured_widths.clone();
                let handle = div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                        format!("resize-{column_id}").into(),
                    ))
                    .debug_selector(move || format!("table-resize-{handle_id}"))
                    .absolute()
                    .style_with(move |s| {
                        s.inset.right = Some(px(0.0).into());
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        s.size.width = Some(px(8.0).into());
                        s.background = Some(gpui::transparent_black().into());
                    })
                    .cursor(CursorStyle::ResizeLeftRight)
                    .hover(move |mut s| {
                        s.background = Some(divider.hsla().into());
                        s
                    })
                    .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                        cx.stop_propagation();
                        let mut state = state_for_handle.borrow_mut();
                        let start_width = state
                            .widths
                            .get(column_index)
                            .copied()
                            .flatten()
                            .or_else(|| {
                                measured_for_handle
                                    .borrow()
                                    .get(column_index)
                                    .copied()
                                    .filter(|width| *width > 0.0)
                            })
                            .unwrap_or(120.0);
                        state.resizing = Some(ColumnResizeDrag {
                            column: column_index,
                            start_x: event.position.x.as_f32(),
                            start_width,
                        });
                        state.reordering = None;
                    });
                head = head.child(handle);
            }
            header_row = header_row.child(head);
        }

        table = table.child(BaseTableHeader::new(
            ElementId::Name(format!("{table_id}-header").into()),
        ).child(header_row));

        // 表体
        let mut body = BaseTableBody::new(ElementId::Name(format!("{table_id}-body").into()))
            .flex()
            .flex_col()
            .flex_1()
            .style_with(|s| s.overflow.y = Some(gpui::Overflow::Scroll));

        for (index, row) in rows.into_iter().enumerate() {
            let row_id = row.id.clone();
            let is_selected = selected.contains(&row_id);
            let active = state.borrow().active == Some(index);
            let disabled = row.disabled;
            let toggle = toggle_row.clone();
            let focus_for_row = focus.clone();
            let checkbox_el = checkbox(&theme, is_selected, false, disabled);
            let mut table_row = BaseTableRow::new(
                ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                    format!("row-{row_id}").into(),
                ),
                index + 2,
            )
            .debug_selector(|| "table-row".into())
            .relative()
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(row_height).into());
                s.border_widths.bottom = Some(px(1.0).into());
                s.border_color = Some(divider.hsla());
                s.background = Some(if is_selected {
                    selected_bg.hsla().into()
                } else {
                    gpui::transparent_black().into()
                });
                s.text.color = Some(if disabled { disabled_fg } else { fg }.hsla());
                if active && table_focused {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(2.0),
                        inset: true,
                    }]);
                }
            })
            .when(!disabled && mode != TableSelectionMode::None, |this| {
                this.cursor_pointer()
                    .hover(move |mut s| {
                        if !is_selected {
                            s.background = Some(hover_bg.hsla().into());
                        }
                        s
                    })
                    .active(move |mut s| {
                        s.background = Some(pressed_bg.hsla().into());
                        s
                    })
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        focus_for_row.focus(window, cx);
                    })
                    .on_click(move |_, window, cx| toggle(index, window, cx))
            });

            if has_selection_column {
                table_row = table_row.child(
                    BaseTableCell::new(
                        ElementId::NamedChild(
                            Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                            format!("row-{row_id}-select").into(),
                        ),
                        1,
                    )
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(|s| {
                        s.size.width = Some(px(36.0).into());
                        s.size.height = Some(px(row_height).into());
                    })
                    .child(checkbox_el),
                );
            }

            let mut cells: Vec<Option<AnyElement>> =
                row.cells.into_iter().map(Some).collect();
            for (render_index, &column_index) in order.iter().enumerate() {
                let Some(cell) = cells.get_mut(column_index).and_then(Option::take) else {
                    continue;
                };
                let width = widths.get(column_index).copied().flatten();
                let column_id = column_ids
                    .get(column_index)
                    .cloned()
                    .unwrap_or_default();
                let debug_row = row_id.clone();
                let debug_column = column_id.clone();
                table_row = table_row.child(
                    BaseTableCell::new(
                        ElementId::NamedChild(
                            Arc::new(ElementId::Name(format!("{table_id}-table").into())),
                            format!("row-{row_id}-cell-{column_id}").into(),
                        ),
                        render_index + 1 + column_offset,
                    )
                    .debug_selector(move || {
                        format!("table-cell-{debug_row}-{debug_column}")
                    })
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.size.height = Some(px(row_height).into());
                        s.padding = padding_refinement(0.0, 12.0);
                        if let Some(width) = width {
                            s.size.width = Some(px(width).into());
                        } else {
                            s.flex_grow = Some(1.0);
                        }
                    })
                    .font_family(family)
                    .text_size(px(cell_role.size()))
                    .line_height(px(cell_role.line_height()))
                    .child(cell),
                );
            }

            if is_selected {
                table_row = table_row.child(div().absolute().style_with(move |s| {
                    s.inset.left = Some(px(0.0).into());
                    s.inset.top = Some(px(0.0).into());
                    s.inset.bottom = Some(px(0.0).into());
                    s.size.width = Some(px(3.0).into());
                    s.background = Some(indicator.hsla().into());
                }));
            }
            body = body.child(table_row);
        }

        let state_for_move = state.clone();
        let state_for_up = state.clone();
        let centers_for_move = header_centers.clone();
        let ids_for_move = column_ids.clone();
        let ids_for_move_up = column_ids.clone();
        let ids_for_reorder = column_ids.clone();
        let on_resize = self.on_column_resize.clone();
        let on_resize_up = self.on_column_resize.clone();
        let on_reorder = self.on_column_reorder.clone();
        let resizable = self.resizable_columns;
        let reorderable = self.reorderable_columns;

        let finish = {
            let state = state_for_up;
            let ids_for_move = ids_for_move_up;
            let on_resize = on_resize_up;
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let mut state = state.borrow_mut();
                let resized = if let Some(drag) = state.resizing.take() {
                    state
                        .widths
                        .get(drag.column)
                        .copied()
                        .flatten()
                        .map(|width| (drag.column, width))
                } else {
                    None
                };
                let mut reordered = None;
                let mut suppress_sort = false;
                if let Some(drag) = state.reordering.take()
                    && drag.moved
                {
                    suppress_sort = true;
                    reordered = Some(
                        state
                            .order
                            .iter()
                            .filter_map(|&column| ids_for_reorder.get(column).cloned())
                            .collect::<Vec<SharedString>>(),
                    );
                }
                state.suppress_sort = suppress_sort;
                drop(state);
                if let Some((column, width)) = resized
                    && let (Some(handler), Some(id)) =
                        (on_resize.as_ref(), ids_for_move.get(column).cloned())
                {
                    handler(&id, width, window, cx);
                }
                if let (Some(handler), Some(order)) = (on_reorder.as_ref(), reordered) {
                    handler(&order, window, cx);
                }
                window.refresh();
            }) as Rc<dyn Fn(&mut Window, &mut App)>
        };

        table
            .child(body)
            .on_mouse_move(move |event, window, cx| {
                let pointer = event.position.x.as_f32();
                let mut state = state_for_move.borrow_mut();
                if let Some(drag) = state.resizing {
                    if !resizable {
                        return;
                    }
                    let width = (drag.start_width + pointer - drag.start_x).max(48.0);
                    state.widths[drag.column] = Some(width);
                    let id = ids_for_move.get(drag.column).cloned();
                    drop(state);
                    if let (Some(handler), Some(id)) = (on_resize.as_ref(), id) {
                        handler(&id, width, window, cx);
                    }
                    window.refresh();
                    return;
                }
                if let Some(drag) = state.reordering {
                    if !reorderable {
                        return;
                    }
                    if !drag.moved && (pointer - drag.start_x).abs() < 4.0 {
                        return;
                    }
                    let centers = centers_for_move.borrow();
                    let target = state
                        .order
                        .iter()
                        .enumerate()
                        .filter_map(|(position, &column)| {
                            centers
                                .get(column)
                                .copied()
                                .filter(|center| *center > 0.0)
                                .map(|center| (position, center))
                        })
                        .min_by(|(_, a), (_, b)| {
                            (a - pointer).abs().total_cmp(&(b - pointer).abs())
                        })
                        .map(|(position, _)| position)
                        .unwrap_or(0);
                    drop(centers);
                    let current = state
                        .order
                        .iter()
                        .position(|&column| column == drag.column)
                        .unwrap_or(0);
                    if target != current {
                        let column = state.order.remove(current);
                        let target = target.min(state.order.len());
                        state.order.insert(target, column);
                    }
                    if let Some(drag) = state.reordering.as_mut() {
                        drag.moved = true;
                    }
                    drop(state);
                    window.refresh();
                }
            })
            .on_mouse_up(MouseButton::Left, {
                let finish = finish.clone();
                move |_, window, cx| finish(window, cx)
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| finish(window, cx))
    }
}
