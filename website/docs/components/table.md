---
title: Table
description: Table 是数据表格，支持排序、多选、列宽拖拽和列重排。
---

# Table

Table 是数据表格，支持排序、多选、列宽拖拽和列重排。

<WasmDemo component="table" />

## 用法

```rust
use fluent_components::{Table, TableColumn, TableRow, TableSelectionMode};

Table::new("people")
    .selection_mode(TableSelectionMode::Multiple)
    .column(TableColumn::new("name", "Name").sortable(true))
    .column(TableColumn::new("role", "Role"))
    .row(
        TableRow::new("ada")
            .cell("Ada Lovelace")
            .cell("Mathematician"),
    )
    .row(
        TableRow::new("grace")
            .cell("Grace Hopper")
            .cell("Rear Admiral"),
    )
    .on_sort_change(|sort, _, _| println!("{sort:?}"));
```

- small 32 / medium 44 行高
- 多选 16px 复选框（全选/半选），选中行 3px 品牌条
- `resizableColumns` 拖拽列右缘调整宽度（最小 48px）
- `reorderableColumns` 拖拽表头重排；重排不会触发排序
- `DataGrid` 是 `Table` 的别名

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Table

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Table。 |
| `column` | `column: TableColumn` | 添加一列。 |
| `columns` | `columns: impl IntoIterator<Item = TableColumn>` | 批量添加列。 |
| `row` | `row: TableRow` | 添加一行。 |
| `rows` | `rows: impl IntoIterator<Item = TableRow>` | 批量添加行。 |
| `selection_mode` | `mode: TableSelectionMode` | 设置单选、多选或不选。 |
| `selected_rows` | `rows: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中行。 |
| `default_selected_rows` | `rows: I`<br>`I: IntoIterator<Item = S>` | 设置初始选中行。 |
| `sort_state` | `sort: TableSort` | 设置受控排序状态。 |
| `default_sort_state` | `sort: TableSort` | 设置初始排序状态。 |
| `height` | `height: f32` | 设置高度。 |
| `size` | `size: TableSize` | 设置尺寸。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `resizable_columns` | `resizable: bool` | 允许拖拽列右缘调整宽度(对应 Fluent resizableColumns)。 |
| `reorderable_columns` | `reorderable: bool` | 允许拖拽表头调整列顺序。 |
| `on_column_resize` | `handler: impl Fn(&SharedString, f32, &mut Window, &mut App)` | 列宽变化时回调(拖拽过程中会连续触发)。 |
| `on_column_reorder` | `handler: impl Fn(&[SharedString], &mut Window, &mut App)` | 列顺序变化时回调，参数为新顺序的列 id。 |
| `on_selection_change` | `handler: impl Fn(Vec<SharedString>, &mut Window, &mut App)` | 选择变化回调。 |
| `on_sort_change` | `handler: impl Fn(Option<TableSort>, &mut Window, &mut App)` | 排序变化回调。 |

#### TableColumn

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`header: impl Into<SharedString>` | 创建 TableColumn。 |
| `width` | `width: f32` | 固定列宽；不设则按 flex 均分。 |
| `sortable` | `sortable: bool` | 设置是否可排序。 |

#### TableRow

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 TableRow。 |
| `cell` | `cell: impl IntoElement` | 添加一个单元格。 |
| `cells` | `cells: impl IntoIterator<Item = AnyElement>` | 批量添加单元格。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |

### 类型

#### TableSort

当前排序列与方向。

| 字段 | 类型 |
|---|---|
| `column` | `SharedString` |
| `direction` | `TableSortDirection` |

### 参数

#### TableSelectionMode

选中模式。对应 DataGrid 的 selectionMode。

| 取值 | 说明 |
|---|---|
| `None`（默认） | 不可选择。 |
| `Single` | 单选。 |
| `Multiselect` | 多选。 |

#### TableSize

尺寸。对应 DataGrid 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |

#### TableSortDirection

排序方向。

| 取值 | 说明 |
|---|---|
| `Ascending` | 升序。 |
| `Descending` | 降序。 |
