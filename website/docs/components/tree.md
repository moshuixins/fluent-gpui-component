---
title: Tree
description: 树形结构、多选与拖拽。
---

# Tree

<WasmDemo component="tree" />

树形结构、多选与拖拽。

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
