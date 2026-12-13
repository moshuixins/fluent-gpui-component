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
