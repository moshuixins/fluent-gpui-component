//! Fluent 2 树。
//!
//! 行为复用 gpui-base 的虚拟化 [`BaseTree`](fluent_base::BaseTree):
//! 层级展开/收起、Up/Down 移动选择、Left/Right 收起/展开、Enter/空格切换、
//! 点击选择与展开、滚动到选中项、Role::Tree。
//!
//! Fluent 视觉:
//!
//! - 行高 medium 32 / small 28,深度每级缩进 16px;
//! - 文件夹左侧 16px 展开箭头(▸/▾),可选 glyph 图标;
//! - 选中 `NeutralBackground1Selected`,hover `NeutralBackground1Hover`,
//!   树获得焦点时选中行有 2px 内嵌焦点环;
//! - 树本身是一个 Tab 停靠点。
//!
//! 层级的展开状态由组件内部持有;`selected` 是受控单选,`on_select` 在
//! 鼠标与键盘改变选中项时触发,`on_expand` 在展开/收起时触发。
//!
//! `selection_mode(TreeSelectionMode::Multi)` 对应 Fluent 的
//! `selectionMode="multiselect"`:每行在展开箭头之后渲染 16px 复选框,
//! 点击复选框或对当前活动项按 Space 切换该节点的选中状态;多选结果通过
//! `selected_items`(受控)与 `on_selection_change` 上报。
//!
//! `draggable(true)` 启用行拖拽:拖动时显示浮动预览,悬停到另一行时按指针
//! 在行内的纵向位置给出 Before/After(文件夹中间为 Inside)投放指示;
//! 释放后通过 `on_move(dragged, target, position)` 通知调用方重排数据。
//! 拖拽本身不修改节点树。

use fluent_base::{
    ActiveTheme, BaseTree, BaseTreeEvent, BaseTreeItem, BaseTreeState, ColorExt, StyleBuilderExt,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::{Color, TextRole};

use crate::icon::{Icon, IconName};
use gpui::{
    App, AppContext as _, ElementId, Focusable as _, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TreeSize {
    Small,
    #[default]
    Medium,
}

impl TreeSize {
    fn row_height(self) -> f32 {
        match self {
            TreeSize::Small => 28.0,
            TreeSize::Medium => 32.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            TreeSize::Small => TextRole::Caption1,
            TreeSize::Medium => TextRole::Body1,
        }
    }
}

/// 拖拽投放位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TreeDropPosition {
    Before,
    After,
    /// 放进目标文件夹(仅目标为文件夹时)。
    Inside,
}

/// 选择模式。对应 Fluent 的 `selectionMode`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TreeSelectionMode {
    /// 单选(默认),保持原有的 `selected` / `on_select` 行为。
    #[default]
    Single,
    /// 多选:显示复选框,使用 `selected_items` / `on_selection_change`。
    Multi,
}

/// 树节点。`icon` 是字形文本(gpui 没有图标集)。
pub struct TreeNode {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    disabled: bool,
    expanded: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            expanded: false,
            children: Vec::new(),
        }
    }

    /// 节点前的字形图标(例如 `"▤"` / `"⌘"`)。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 初始展开(仅影响第一次挂载)。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(children);
        self
    }
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type MoveHandler =
    Rc<dyn Fn(&SharedString, &SharedString, TreeDropPosition, &mut Window, &mut App)>;

#[derive(Clone)]
struct TreeDragPayload {
    id: SharedString,
    label: SharedString,
    is_folder: bool,
}

#[derive(Default)]
struct TreeDragState {
    hover: Option<(SharedString, TreeDropPosition)>,
}

/// 拖拽时跟随指针的浮动预览。
struct TreeDragPreview {
    label: SharedString,
    is_folder: bool,
}

impl gpui::Render for TreeDragPreview {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .flex()
            .items_center()
            .style_with(move |s| {
                s.padding = padding_refinement(4.0, 10.0);
                s.background = Some(theme.colors.neutral_background_1.hsla().into());
                s.border_widths = fluent_base::border_refinement(1.0);
                s.border_color = Some(theme.colors.neutral_stroke_2.hsla());
                s.corner_radii = corners_refinement(4.0);
                s.text.color = Some(theme.colors.neutral_foreground_1.hsla());
            })
            .text_size(px(14.0))
            .child(if self.is_folder {
                format!("▸ {}", self.label)
            } else {
                self.label.to_string()
            })
    }
}

fn is_descendant(items: &[BaseTreeItem], ancestor: &SharedString, target: &SharedString) -> bool {
    find_item(items, ancestor)
        .and_then(|item| item.ancestors(target))
        .is_some_and(|path| path.iter().any(|ancestor_item| ancestor_item.id == *ancestor))
}

fn toggle_multi_selection(
    selection: &Rc<RefCell<Vec<SharedString>>>,
    handler: &Option<SelectionChangeHandler>,
    id: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let mut next = selection.borrow().clone();
    if let Some(index) = next.iter().position(|selected| selected == id) {
        next.remove(index);
    } else {
        next.push(id.clone());
    }
    *selection.borrow_mut() = next.clone();
    if let Some(handler) = handler.as_ref() {
        handler(&next, window, cx);
    }
    window.refresh();
}

struct TreeOwned {
    state: gpui::Entity<BaseTreeState>,
    items: Vec<BaseTreeItem>,
    expand: Rc<RefCell<Option<ExpandHandler>>>,
    _subscribed: Subscription,
    _observed: Subscription,
}

fn to_base_node(node: TreeNode) -> BaseTreeItem {
    let mut item = BaseTreeItem::new(node.id, node.label)
        .expanded(node.expanded)
        .disabled(node.disabled);
    for child in node.children {
        item = item.child(to_base_node(child));
    }
    item
}

fn collect_icons(nodes: &[TreeNode], icons: &mut HashMap<SharedString, SharedString>) {
    for node in nodes {
        if let Some(icon) = node.icon.clone() {
            icons.insert(node.id.clone(), icon);
        }
        collect_icons(&node.children, icons);
    }
}

fn find_item<'a>(items: &'a [BaseTreeItem], id: &str) -> Option<&'a BaseTreeItem> {
    for item in items {
        if item.id.as_ref() == id {
            return Some(item);
        }
        if let Some(found) = find_item(&item.children, id) {
            return Some(found);
        }
    }
    None
}

/// Fluent 树。
#[derive(IntoElement)]
pub struct Tree {
    id: SharedString,
    nodes: Vec<TreeNode>,
    size: TreeSize,
    height: f32,
    selected: Option<SharedString>,
    selection_mode: TreeSelectionMode,
    selected_items: Option<Vec<SharedString>>,
    draggable: bool,
    on_move: Option<MoveHandler>,
    on_select: Option<SelectHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
    on_expand: Option<ExpandHandler>,
}

impl Tree {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            nodes: Vec::new(),
            size: TreeSize::Medium,
            height: 240.0,
            selected: None,
            selection_mode: TreeSelectionMode::Single,
            selected_items: None,
            draggable: false,
            on_move: None,
            on_select: None,
            on_selection_change: None,
            on_expand: None,
        }
    }

    pub fn node(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    pub fn nodes(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.nodes.extend(nodes);
        self
    }

    pub fn size(mut self, size: TreeSize) -> Self {
        self.size = size;
        self
    }

    /// 虚拟列表视口高度(默认 240)。
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// 受控选中节点 id(单选模式)。
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// 选择模式:single(默认)/ multi。
    pub fn selection_mode(mut self, mode: TreeSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// 受控多选集合(仅 `TreeSelectionMode::Multi`)。
    pub fn selected_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.selected_items = Some(items.into_iter().map(Into::into).collect());
        self
    }

    /// 多选集合变化回调(仅 `TreeSelectionMode::Multi`)。
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// 启用行拖拽(需要同时提供 [`Tree::on_move`])。
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// 拖拽释放回调:`(被拖节点, 目标节点, Before/After/Inside)`。
    /// 组件不修改节点树,调用方据此重排/移动数据。
    pub fn on_move(
        mut self,
        handler: impl Fn(&SharedString, &SharedString, TreeDropPosition, &mut Window, &mut App)
        + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(handler));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_expand(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let multi = self.selection_mode == TreeSelectionMode::Multi;
        let size = self.size;
        let row_height = size.row_height();
        let role = size.text().style();
        let family = theme.font_family;
        let selected_bg = c.neutral_background_1_selected;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let fg = c.neutral_foreground_1;
        let muted = c.neutral_foreground_3;
        let disabled_fg = c.neutral_foreground_disabled;
        let focus_color = c.stroke_focus_2;
        let drop_color = c.compound_brand_stroke;
        let radius = theme.radius(fluent_tokens::Radius::Medium);

        let icons: Rc<HashMap<SharedString, SharedString>> = {
            let mut map = HashMap::new();
            collect_icons(&self.nodes, &mut map);
            Rc::new(map)
        };
        let nodes = self.nodes;
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{}-tree-owned", self.id).into()),
            cx,
            move |window, cx| {
                let items: Vec<BaseTreeItem> = nodes.into_iter().map(to_base_node).collect();
                let state = cx.new(|cx| BaseTreeState::new(cx).items(items.clone()));
                let expand: Rc<RefCell<Option<ExpandHandler>>> = Rc::new(RefCell::new(None));
                let handle = window.window_handle();
                let observe_handle = window.window_handle();
                let observed = cx.observe(&state, move |_, _, cx| {
                    observe_handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                let subscribed = {
                    let expand = expand.clone();
                    cx.subscribe(&state, move |_, _, event: &BaseTreeEvent, cx| {
                        let (id, open) = match event {
                            BaseTreeEvent::Expanded(id) => (id.clone(), true),
                            BaseTreeEvent::Collapsed(id) => (id.clone(), false),
                        };
                        let handler = expand.borrow().clone();
                        if let Some(handler) = handler {
                            handle
                                .update(cx, |_, window, cx| handler(&id, open, window, cx))
                                .ok();
                        }
                    })
                };
                TreeOwned {
                    state,
                    items,
                    expand,
                    _subscribed: subscribed,
                    _observed: observed,
                }
            },
        );
        let (state, items, expand_cell) = {
            let owned = owned.read(cx);
            (owned.state.clone(), owned.items.clone(), owned.expand.clone())
        };
        *expand_cell.borrow_mut() = self.on_expand.clone();

        let focus = state.read(cx).focus_handle(cx).tab_stop(true);
        let last_selected = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tree-selected", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(None::<SharedString>)),
            )
            .read(cx)
            .clone();

        // 多选集合:受控 prop 优先,否则保留组件内部状态。
        let multi_selection = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tree-multi-selection", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(Vec::<SharedString>::new())),
            )
            .read(cx)
            .clone();
        if multi && let Some(desired) = self.selected_items.clone() {
            let mut current = multi_selection.borrow_mut();
            if *current != desired {
                *current = desired;
            }
        }

        // 选中变化(鼠标/键盘)通过轮询发现,并延迟回调以避免在渲染中重入。
        let current = state
            .read(cx)
            .selected_item()
            .map(|item| item.id.clone());
        if !multi && current != *last_selected.borrow() {
            *last_selected.borrow_mut() = current.clone();
            if let (Some(handler), Some(id)) = (self.on_select.clone(), current.clone()) {
                window.defer(cx, move |window, cx| handler(&id, window, cx));
            }
        } else if multi {
            // 多选模式只把 BaseTree 的选中项当作“活动项”,不上报单选回调。
            *last_selected.borrow_mut() = current.clone();
        }
        // 受控单选:外部 prop 变化时同步回去,并视为已处理。
        if !multi
            && let Some(desired) = self.selected.clone()
            && current.as_ref() != Some(&desired)
            && let Some(item) = find_item(&items, desired.as_ref())
        {
            let item = item.clone();
            state.update(cx, |state, cx| state.set_selected_item(Some(&item), cx));
            *last_selected.borrow_mut() = Some(desired);
        }

        let drag_state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tree-drag-state", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(TreeDragState::default())),
            )
            .read(cx)
            .clone();
        let drag_enabled = self.draggable && self.on_move.is_some();
        let move_handler = self.on_move.clone();
        let items_for_drag = items.clone();
        let tree_id = self.id.clone();
        let icons_for_item = icons.clone();
        let focus_for_item = focus.clone();
        let multi_selection_for_item = multi_selection.clone();
        let selection_handler_for_item = self.on_selection_change.clone();
        let state_for_check = state.clone();
        let checkbox_bg = c.compound_brand_background;
        let checkbox_bg_hover = c.compound_brand_background_hover;
        let checkbox_mark = c.neutral_foreground_on_brand;
        let checkbox_surface = c.neutral_background_1;
        let checkbox_surface_hover = c.neutral_background_1_hover;
        let checkbox_border = c.neutral_stroke_accessible;
        let checkbox_border_hover = c.neutral_stroke_accessible_hover;
        let checkbox_border_disabled = c.neutral_stroke_disabled;
        let checkbox_disabled_fg = c.neutral_foreground_disabled;
        let checkbox_radius = theme.radius(fluent_tokens::Radius::Small);
        let tree = BaseTree::new(&state)
            .item(move |_index, entry, entry_state, window, cx| {
                let depth = entry.depth();
                let is_folder = entry.is_folder();
                let expanded = entry.is_expanded();
                let disabled = entry.is_disabled();
                let multi_checked = multi
                    && multi_selection_for_item
                        .borrow()
                        .iter()
                        .any(|selected| selected == &entry.item().id);
                let selected = if multi {
                    multi_checked
                } else {
                    entry_state.is_selected()
                };
                let active = entry_state.is_selected();
                let id = entry.item().id.clone();
                let label = entry.item().label.clone();
                let icon = icons_for_item.get(&id).cloned();
                let focused = focus_for_item.is_focused(window);
                let row_id = ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{tree_id}-tree").into())),
                    id.clone(),
                );
                let debug_id = id.clone();
                let mut row = div()
                    .id(row_id.clone())
                    .debug_selector(move || format!("tree-item-{debug_id}"))
                    .relative()
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.size.height = Some(px(row_height).into());
                        s.padding = padding_refinement(0.0, 8.0);
                        s.padding.left = Some(px(4.0 + depth as f32 * 16.0).into());
                        s.corner_radii = corners_refinement(radius);
                        s.gap = gap_refinement(6.0, 0.0);
                        s.background = Some(if selected {
                            selected_bg.hsla().into()
                        } else {
                            gpui::transparent_black().into()
                        });
                        s.text.color = Some(if disabled { disabled_fg } else { fg }.hsla());
                        if focused && active {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(2.0),
                                inset: true,
                            }]);
                        }
                    })
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .when(!disabled, |this| {
                        this.hover(move |mut s| {
                            if !selected {
                                s.background = Some(hover_bg.hsla().into());
                            }
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.hsla().into());
                            s
                        })
                    });

                let chevron = is_folder.then_some(if expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                });
                row = row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(12.0))
                        .text_color(muted.hsla())
                        .style_with(|s| {
                            s.size.width = Some(px(16.0).into());
                            s.size.height = Some(px(16.0).into());
                        })
                        .when_some(chevron, |this, name| {
                            this.child(Icon::new(name).size(12.0).color(muted))
                        }),
                );
                if multi {
                    let checkbox_id = ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{tree_id}-tree").into())),
                        format!("checkbox-{id}").into(),
                    );
                    let debug_checkbox = id.clone();
                    let item_for_check = entry.item().clone();
                    let selected_for_check = multi_selection_for_item.clone();
                    let handler_for_check = selection_handler_for_item.clone();
                    let focus_for_check = focus_for_item.clone();
                    let state_for_check = state_for_check.clone();
                    let checked = multi_checked;
                    let checkbox = div()
                        .id(checkbox_id)
                        .debug_selector(move || format!("tree-checkbox-{debug_checkbox}"))
                        .role(Role::CheckBox)
                        .aria_label(label.clone())
                        .aria_toggled(if checked {
                            gpui::accesskit::Toggled::True
                        } else {
                            gpui::accesskit::Toggled::False
                        })
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            s.size.width = Some(px(16.0).into());
                            s.size.height = Some(px(16.0).into());
                            s.corner_radii = corners_refinement(checkbox_radius);
                            s.border_widths = fluent_base::border_refinement(1.0);
                            if disabled {
                                s.background = Some(checkbox_surface.hsla().into());
                                s.border_color =
                                    Some(checkbox_border_disabled.hsla());
                                s.text.color = Some(checkbox_disabled_fg.hsla());
                            } else if checked {
                                s.background = Some(checkbox_bg.hsla().into());
                                s.border_color = Some(checkbox_bg.hsla());
                                s.text.color = Some(checkbox_mark.hsla());
                            } else {
                                s.background = Some(checkbox_surface.hsla().into());
                                s.border_color = Some(checkbox_border.hsla());
                                s.text.color = Some(Color::TRANSPARENT.hsla());
                            }
                        })
                        .font_family(family)
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .when(!disabled, |this| {
                            this.cursor_pointer()
                                .hover(move |mut s| {
                                    if checked {
                                        s.background =
                                            Some(checkbox_bg_hover.hsla().into());
                                        s.border_color =
                                            Some(checkbox_bg_hover.hsla());
                                    } else {
                                        s.background =
                                            Some(checkbox_surface_hover.hsla().into());
                                        s.border_color =
                                            Some(checkbox_border_hover.hsla());
                                    }
                                    s
                                })
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    focus_for_check.focus(window, cx);
                                })
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    state_for_check.update(cx, |state, cx| {
                                        state.set_selected_item(
                                            Some(&item_for_check),
                                            cx,
                                        );
                                    });
                                    toggle_multi_selection(
                                        &selected_for_check,
                                        &handler_for_check,
                                        &item_for_check.id,
                                        window,
                                        cx,
                                    );
                                })
                        })
                        .when(checked, |this| {
                            let mark_debug = id.clone();
                            this.child(
                                div()
                                    .debug_selector(move || {
                                        format!("tree-checkbox-{mark_debug}-checked")
                                    })
                                    .child(
                                        Icon::new(IconName::Checkmark)
                                            .filled(true)
                                            .size(12.0)
                                            .color(checkbox_mark),
                                    ),
                            )
                        });
                    row = row.child(checkbox);
                }
                if let Some(icon) = icon {
                    row = row.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .line_height(gpui::relative(1.0))
                            .text_size(px(16.0))
                            .child(icon),
                    );
                }
                row = row.child(div().flex_1().truncate().child(label.clone()));

                let drop_position = drag_state
                    .borrow()
                    .hover
                    .as_ref()
                    .filter(|(target, _)| target == &id)
                    .map(|(_, position)| *position)
                    .filter(|_| cx.has_active_drag());
                if let Some(position) = drop_position {
                    let indicator = div()
                        .debug_selector(move || {
                            match position {
                                TreeDropPosition::Before => "tree-drop-before".to_string(),
                                TreeDropPosition::After => "tree-drop-after".to_string(),
                                TreeDropPosition::Inside => "tree-drop-inside".to_string(),
                            }
                        })
                        .absolute()
                        .style_with(move |s| match position {
                            TreeDropPosition::Before => {
                                s.inset.left = Some(px(0.0).into());
                                s.inset.right = Some(px(0.0).into());
                                s.inset.top = Some(px(0.0).into());
                                s.size.height = Some(px(2.0).into());
                                s.background = Some(drop_color.hsla().into());
                            }
                            TreeDropPosition::After => {
                                s.inset.left = Some(px(0.0).into());
                                s.inset.right = Some(px(0.0).into());
                                s.inset.bottom = Some(px(0.0).into());
                                s.size.height = Some(px(2.0).into());
                                s.background = Some(drop_color.hsla().into());
                            }
                            TreeDropPosition::Inside => {
                                s.inset.left = Some(px(0.0).into());
                                s.inset.right = Some(px(0.0).into());
                                s.inset.top = Some(px(0.0).into());
                                s.inset.bottom = Some(px(0.0).into());
                                s.border_widths = fluent_base::border_refinement(2.0);
                                s.border_color = Some(drop_color.hsla());
                            }
                        });
                    row = row.child(indicator);
                }

                if drag_enabled && !disabled {
                    let payload = TreeDragPayload {
                        id: id.clone(),
                        label: label.clone(),
                        is_folder,
                    };
                    row = row.on_drag(payload, move |payload, _, _, cx| {
                        cx.new(|_| TreeDragPreview {
                            label: payload.label.clone(),
                            is_folder: payload.is_folder,
                        })
                    });
                    let drag_for_move = drag_state.clone();
                    let id_for_move = id.clone();
                    let items_for_move = items_for_drag.clone();
                    row = row.on_drag_move::<TreeDragPayload>(
                        move |event, window, _cx| {
                            let pointer_y = event.event.position.y.as_f32();
                            let top = event.bounds.origin.y.as_f32();
                            let height = event.bounds.size.height.as_f32();
                            // on_drag_move 会对所有已渲染行触发,只处理指针
                            // 真正落在此行纵向范围内的那一次。
                            if height <= 0.0 || pointer_y < top || pointer_y > top + height
                            {
                                return;
                            }
                            let dragged = event.drag(_cx);
                            let rel = (pointer_y - top) / height;
                            let position = if is_folder && (0.25..=0.75).contains(&rel)
                            {
                                TreeDropPosition::Inside
                            } else if rel < 0.5 {
                                TreeDropPosition::Before
                            } else {
                                TreeDropPosition::After
                            };
                            let valid = dragged.id != id_for_move
                                && !is_descendant(
                                    &items_for_move,
                                    &dragged.id,
                                    &id_for_move,
                                );
                            let next = valid.then(|| (id_for_move.clone(), position));
                            let mut state = drag_for_move.borrow_mut();
                            if state.hover != next {
                                state.hover = next;
                                drop(state);
                                window.refresh();
                            }
                        },
                    );
                    let drag_for_drop = drag_state.clone();
                    let id_for_drop = id.clone();
                    let items_for_drop = items_for_drag.clone();
                    let move_handler_for_drop = move_handler.clone();
                    row = row.on_drop::<TreeDragPayload>(
                        move |payload, window, cx| {
                            if payload.id == id_for_drop
                                || is_descendant(
                                    &items_for_drop,
                                    &payload.id,
                                    &id_for_drop,
                                )
                            {
                                return;
                            }
                            let hover = drag_for_drop.borrow_mut().hover.take();
                            if let Some((target, position)) = hover
                                && target == id_for_drop
                                && let Some(handler) = move_handler_for_drop.as_ref()
                            {
                                handler(&payload.id, &id_for_drop, position, window, cx);
                            }
                            window.refresh();
                        },
                    );
                }
                row.into_any_element()
            })
            .list_style(gpui::StyleRefinement::default().size_full())
            .style_with(move |s| {
                s.size.height = Some(px(self.height).into());
                s.size.width = Some(gpui::relative(1.0).into());
            });

        let tree = tree.into_any_element();
        if multi {
            let state_for_space = state.clone();
            let selection_for_space = multi_selection.clone();
            let handler_for_space = self.on_selection_change.clone();
            div()
                .id(ElementId::Name(format!("{}-tree-keys", self.id).into()))
                .capture_key_down(move |event, window, cx| {
                    if event.keystroke.key.as_str() != "space" {
                        return;
                    }
                    let Some(item) = state_for_space.read(cx).selected_item().cloned()
                    else {
                        return;
                    };
                    if item.is_disabled() {
                        return;
                    }
                    cx.stop_propagation();
                    toggle_multi_selection(
                        &selection_for_space,
                        &handler_for_space,
                        &item.id,
                        window,
                        cx,
                    );
                })
                .child(tree)
                .into_any_element()
        } else {
            tree
        }
    }
}
