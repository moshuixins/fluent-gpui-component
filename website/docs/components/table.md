---
title: Table
description: 数据表格；DataGrid 是别名。
---

# Table

<WasmDemo component="table" />

数据表格；DataGrid 是别名。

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
