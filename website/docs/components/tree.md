---
title: Tree
description: Tree 显示树形结构，支持展开、多选和拖拽排序。
---

# Tree

Tree 显示树形结构，支持展开、多选和拖拽排序。

<WasmDemo component="tree" />

## 用法

```rust
use fluent_components::{Tree, TreeNode, TreeSelectionMode, TreeSize};

Tree::new("files")
    .size(TreeSize::Medium)
    .selection_mode(TreeSelectionMode::Single)
    .node(
        TreeNode::new("src", "src")
            .expanded(true)
            .child(TreeNode::new("main", "main.rs"))
            .child(TreeNode::new("lib", "lib.rs")),
    )
    .on_select(|id, _, _| println!("{id}"));
```

Up/Down 移动，Left/Right 收起/展开，Enter 选择；`draggable(true)` + `on_move` 支持重排并显示 Before/After/Inside 指示。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Tree

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Tree。 |
| `node` | `node: TreeNode` | 添加节点。 |
| `nodes` | `nodes: impl IntoIterator<Item = TreeNode>` | 批量添加节点。 |
| `size` | `size: TreeSize` | 设置尺寸。 |
| `height` | `height: f32` | 虚拟列表视口高度(默认 240)。 |
| `selected` | `id: impl Into<SharedString>` | 受控选中节点 id(单选模式)。 |
| `selection_mode` | `mode: TreeSelectionMode` | 设置单选或多选。 |
| `selected_items` | `items: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中节点。 |
| `on_selection_change` | `handler: impl Fn(&[SharedString], &mut Window, &mut App)` | 多选集合变化回调(仅 TreeSelectionMode::Multi)。 |
| `draggable` | `draggable: bool` | 允许拖拽节点。 |
| `on_move` | `handler: impl Fn(&SharedString, &SharedString, TreeDropPosition, &mut Window, &mut App)` | 拖拽释放回调：(被拖节点，目标节点，Before/After/Inside)。 组件不修改节点树，调用方据此重排/移动数据。 |
| `on_select` | `handler: impl Fn(&SharedString, &mut Window, &mut App)` | 选中回调。 |
| `on_expand` | `handler: impl Fn(&SharedString, bool, &mut Window, &mut App)` | 展开状态变化回调。 |

#### TreeNode

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 创建 TreeNode。 |
| `icon` | `icon: impl Into<SharedString>` | 节点前的图标(例如 Fluent Icon 或任意元素)。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `expanded` | `expanded: bool` | 初始展开(仅影响第一次挂载)。 |
| `child` | `child: TreeNode` | 添加子元素。 |
| `children` | `children: impl IntoIterator<Item = TreeNode>` | 批量添加子元素。 |

### 参数

#### TreeSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |

#### TreeDropPosition

拖拽投放位置。

| 取值 | 说明 |
|---|---|
| `Before` | 位于前面。 |
| `After` | 位于后面。 |
| `Inside` | 放进目标文件夹(仅目标为文件夹时)。 |

#### TreeSelectionMode

选择模式。对应 Fluent 的 selectionMode。

| 取值 | 说明 |
|---|---|
| `Single`（默认） | 单选(默认),保持原有的 selected / on_select 行为。 |
| `Multi` | 多选：显示复选框，使用 selected_items / on_selection_change。 |
