//! Widget translation: buttons, inputs, tabs, tables, virtual lists,
//! clipboard widgets and scroll restoration.
//!
//! NSH has no styled widget layer, so each widget is composed from `view()`
//! / `text()` / `input()` / `list()` and styled with the app's
//! [`nsh_base::theme()`] tokens. Everything is controlled: the quoin node's
//! fields are the state, and events are reported back through the node's
//! handlers.

use crate::input::record_value;
use crate::node::{input_ref, list_ref, render, render_icon, run_handler};
use crate::style::apply_style_cmds;
use nsh_core::element::{
    AdaptiveColor, AnyElement, Element, ElementRef, Interactive, IntoElement, ListLayout,
    ParentElement, Position, ScrollEvent, Styled, after_render, dynamic, element_ref, input, list,
    px, scroll, set_clipboard_text, text, view,
};
use quoin_ui::{
    ButtonNode, ButtonSize, ClipboardNode, InputNode, NodeButtonVariant, ScrollRestorationNode,
    TabBarNode, TableNode, VirtualListNode,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Renders a [`ButtonNode`] as a styled pressable view.
pub(crate) fn render_button(node: ButtonNode) -> AnyElement {
    let theme = nsh_base::theme();
    let (fill, text_color, border_color) = match node.variant {
        NodeButtonVariant::Default => (None, theme.foreground, Some(theme.border)),
        NodeButtonVariant::Primary => (Some(theme.primary), theme.primary_foreground, None),
        NodeButtonVariant::Ghost => (None, theme.foreground, None),
        NodeButtonVariant::Destructive => (
            Some(theme.destructive),
            AdaptiveColor::rgb(0xffff_ffff, 0xffff_ffff),
            None,
        ),
    };
    let (height, padding_x, font_size) = match node.size {
        ButtonSize::XSmall => (24.0, 6.0, 12.0),
        ButtonSize::Small => (28.0, 8.0, 13.0),
        ButtonSize::Medium => (32.0, 10.0, 14.0),
    };
    let mut el = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .h(px(height))
        .px(px(padding_x))
        .rounded(px(6.0))
        .cursor_pointer()
        .text_color(text_color)
        .key(node.id.clone())
        .test_id(&node.id);
    if let Some(fill) = fill {
        el = el.bg(fill);
    }
    if let Some(border_color) = border_color {
        el = el.border(px(1.0)).border_color(border_color);
    }
    if node.variant == NodeButtonVariant::Ghost {
        let accent = theme.accent;
        el = el.hover(move |style| style.bg(accent));
    }
    el = apply_style_cmds(el, &node.style.cmds);
    if let Some(icon) = &node.icon {
        el = el.child(render_icon(icon, 14.0));
    }
    if let Some(label) = &node.label {
        el = el.child(
            text(label.clone())
                .text_size(px(font_size))
                .text_color(text_color),
        );
    }
    if let Some(handler) = node.on_click.clone() {
        el = el.on_press(move || run_handler(&handler));
    }
    if let Some(tooltip) = node.tooltip.clone() {
        el = el.tooltip(text(tooltip).into_element());
    }
    el.into_element()
}

/// Renders an [`InputNode`] as a controlled NSH `input()` host element.
///
/// `value` is bound into the input; `on_change` mirrors the live text for
/// [`quoin_ui::NodeEnv::input_value`] before calling the quoin callback.
/// `cleanable` has no affordance (NSH's input has none) and is ignored;
/// `small` and `prefix_icon` are composed here.
pub(crate) fn render_input(node: InputNode) -> AnyElement {
    let theme = nsh_base::theme();
    let height = if node.small { 28.0 } else { 32.0 };
    record_value(&node.id, &node.value);
    let target = input_ref(&node.id);
    let id = node.id.clone();
    let on_change = node.on_change.clone();
    let mut field = input()
        .value(node.value.clone())
        .h(px(height))
        .flex_1()
        .min_w(px(0.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .border(px(1.0))
        .border_color(theme.input)
        .bg(theme.background)
        .text_color(theme.foreground)
        .text_size(px(if node.small { 12.0 } else { 14.0 }))
        .key(node.id.clone())
        .test_id(&node.id)
        .element_ref(&target);
    if let Some(placeholder) = node.placeholder.clone() {
        field = field.placeholder(placeholder);
    }
    field = field.on_change(move |value: &str| {
        record_value(&id, value);
        if let Some(on_change) = &on_change {
            on_change(value.to_owned());
        }
    });
    match &node.prefix_icon {
        Some(prefix) => view()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(render_icon(prefix, 14.0))
            .child(field)
            .into_element(),
        None => field.into_element(),
    }
}

/// Renders a [`TabBarNode`]: a row of tabs, each reporting its index.
pub(crate) fn render_tab_bar(node: TabBarNode) -> AnyElement {
    let theme = nsh_base::theme();
    let mut bar = view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .border_b(px(1.0))
        .border_color(theme.border)
        .key(node.id.clone())
        .test_id(&node.id);
    for (index, tab) in node.tabs.iter().enumerate() {
        let selected = index == node.selected;
        let mut tab_el = view()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .px(px(10.0))
            .py(px(6.0))
            .cursor_pointer()
            .on_press({
                let on_select = Rc::clone(&node.on_select);
                move || on_select(index)
            });
        if selected {
            tab_el = tab_el
                .bg(theme.accent)
                .text_color(theme.foreground)
                .border_b(px(2.0))
                .border_color(theme.primary);
        } else {
            tab_el = tab_el.text_color(theme.muted_foreground);
        }
        if let Some(icon) = &tab.icon {
            tab_el = tab_el.child(render_icon(icon, 14.0));
        }
        tab_el = tab_el.child(text(tab.label.clone()));
        bar = bar.child(tab_el);
    }
    bar.into_element()
}

thread_local! {
    static SORT_ORDER: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Flips the adapter-side ascending flag for `(table, column)` and returns
/// the new value. The table itself stays controlled by the panel.
fn toggle_sort(table: &str, column: &str) -> bool {
    let key = format!("{table}\u{1f}{column}");
    SORT_ORDER.with(|orders| {
        let mut orders = orders.borrow_mut();
        let ascending = orders.get(&key).copied().unwrap_or(true);
        let next = !ascending;
        orders.insert(key, next);
        next
    })
}

/// Renders a [`TableNode`] as header row + rows of `view()` cells. Column
/// widths are honoured; a sortable header reports `(key, ascending)` to
/// `on_sort`; `bordered`, `stripe` and `small` map to borders, row
/// backgrounds and cell padding.
pub(crate) fn render_table(node: TableNode) -> AnyElement {
    let theme = nsh_base::theme();
    let padding_y = if node.small { 2.0 } else { 5.0 };
    let mut table = view()
        .flex_col()
        .w_full()
        .min_w(px(0.0))
        .key(node.id.clone())
        .test_id(&node.id);
    let mut header = view()
        .flex_row()
        .items_center()
        .border_b(px(1.0))
        .border_color(theme.border);
    for column in &node.columns {
        let mut header_cell = view()
            .flex_row()
            .items_center()
            .px(px(8.0))
            .py(px(padding_y));
        header_cell = match column.width {
            Some(width) => header_cell.w(px(width)),
            None => header_cell.flex_1().min_w(px(0.0)),
        };
        if column.sortable
            && let Some(on_sort) = node.on_sort.clone()
        {
            let table_id = node.id.clone();
            let column_key = column.key.clone();
            header_cell = header_cell.cursor_pointer().on_press(move || {
                let ascending = toggle_sort(&table_id, &column_key);
                on_sort(&column_key, ascending);
            });
        }
        header_cell =
            header_cell.child(text(column.label.clone()).text_color(theme.muted_foreground));
        header = header.child(header_cell);
    }
    table = table.child(header);
    for row_index in 0..node.row_count {
        let mut row = view().flex_row().items_center();
        if node.bordered {
            row = row.border_b(px(1.0)).border_color(theme.border);
        }
        if node.stripe && row_index % 2 == 1 {
            row = row.bg(theme.muted);
        }
        for (column_index, column) in node.columns.iter().enumerate() {
            let mut cell = view().px(px(8.0)).py(px(padding_y));
            cell = match column.width {
                Some(width) => cell.w(px(width)),
                None => cell.flex_1().min_w(px(0.0)),
            };
            cell = cell.child(render((node.cell)(row_index, column_index)));
            row = row.child(cell);
        }
        table = table.child(row);
    }
    table.into_element()
}

/// Renders a [`VirtualListNode`] as an NSH virtualized `list()`: only the
/// rows near the viewport exist, and each cell's content rebuilds through a
/// `dynamic` region when the cell is recycled to another index.
pub(crate) fn render_virtual_list(node: VirtualListNode) -> AnyElement {
    let target = list_ref(&node.id);
    let render_item = node.render_item.clone();
    list(node.count, move |at: Position| {
        let render_item = Rc::clone(&render_item);
        dynamic(move || render(render_item(at.index())))
    })
    .estimated_item_size(px(node.item_height))
    .key(node.id.clone())
    .test_id(&node.id)
    .element_ref(&target)
    .into_element()
}

/// Renders a [`ClipboardNode`] as a pressable copy button.
pub(crate) fn render_clipboard(node: ClipboardNode) -> AnyElement {
    let theme = nsh_base::theme();
    let value = node.value.clone();
    let mut el = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .px(px(6.0))
        .py(px(4.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_color(theme.foreground)
        .key(node.id.clone())
        .test_id(&node.id)
        .on_press(move || {
            let _ = set_clipboard_text(value.clone());
        });
    el = el.child(render_icon("copy", 14.0)).child(text("copy"));
    if let Some(tooltip) = node.tooltip.clone() {
        el = el.tooltip(text(tooltip).into_element());
    }
    el.into_element()
}

/// What the scroll listener reads at event time: the latest render's
/// policy closures, updated in place every time the node renders.
struct ScrollPolicy {
    current_key: Rc<dyn Fn() -> Option<String>>,
    save_offset: quoin_ui::node::SaveOffsetFn,
}

struct ScrollState {
    element: ElementRef,
    listened: Option<nsh_core::NodeId>,
    last_key: Option<String>,
    policy: Option<ScrollPolicy>,
}

thread_local! {
    static SCROLLS: RefCell<HashMap<String, ScrollState>> = RefCell::new(HashMap::new());
}

/// Renders a [`ScrollRestorationNode`]: a `scroll()` whose [`ElementRef`] is
/// bound after this render commits, with a scroll listener attached to the
/// node it names. The listener saves offsets under the current key; a key
/// change schedules a restore via `after_render`, so the scroll target
/// exists when the offset is applied. `skip_once` suppresses that restore
/// for the next key change.
pub(crate) fn render_scroll_restoration(node: ScrollRestorationNode) -> AnyElement {
    let handle_id = node.handle_id.clone();
    // A fresh ref on each render: when the surrounding tree rebuilds, the
    // new scroll node gets this ref attached during the commit while the
    // previous element's release detaches the previous one. Reusing one ref
    // across rebuilds would leave it unbound.
    let target = element_ref();
    SCROLLS.with(|scrolls| {
        let mut scrolls = scrolls.borrow_mut();
        let state = scrolls
            .entry(handle_id.clone())
            .or_insert_with(|| ScrollState {
                element: target,
                listened: None,
                last_key: None,
                policy: None,
            });
        state.element = target;
        state.policy = Some(ScrollPolicy {
            current_key: Rc::clone(&node.current_key),
            save_offset: Rc::clone(&node.save_offset),
        });
    });
    let listen_id = handle_id.clone();
    after_render(move || {
        let target = SCROLLS.with(|scrolls| {
            scrolls.borrow().get(&listen_id).map(|state| state.element)
        });
        let Some(target) = target else {
            return;
        };
        let Some(node_id) = target.node() else {
            return;
        };
        let attach = SCROLLS.with(|scrolls| {
            let mut scrolls = scrolls.borrow_mut();
            let state = scrolls
                .get_mut(&listen_id)
                .expect("scroll state inserted");
            if state.listened == Some(node_id) {
                false
            } else {
                state.listened = Some(node_id);
                true
            }
        });
        if !attach {
            return;
        }
        target.listen_scroll(move |event: &ScrollEvent| {
            let saver = SCROLLS.with(|scrolls| {
                scrolls.borrow().get(&listen_id).and_then(|state| {
                    state.policy.as_ref().map(|policy| {
                        (
                            Rc::clone(&policy.current_key),
                            Rc::clone(&policy.save_offset),
                        )
                    })
                })
            });
            if let Some((current_key, save_offset)) = saver
                && let Some(key) = current_key()
            {
                save_offset(&key, event.offset.y.0);
            }
        });
    });
    let key = (node.current_key)();
    let changed = SCROLLS.with(|scrolls| {
        let mut scrolls = scrolls.borrow_mut();
        let state = scrolls.get_mut(&handle_id).expect("scroll state inserted");
        if state.last_key == key {
            return None;
        }
        state.last_key.clone_from(&key);
        Some(key)
    });
    if let Some(Some(key)) = changed
        && !(node.skip_once)()
        && let Some(offset) = (node.saved_offset)(&key)
    {
        // Read the ref back after the commit: a later render of the same
        // region in this round leaves its ref as the one bound.
        let restore_id = handle_id.clone();
        after_render(move || {
            let target = SCROLLS.with(|scrolls| {
                scrolls
                    .borrow()
                    .get(&restore_id)
                    .map(|state| state.element)
            });
            if let Some(target) = target {
                target.scroll_to_offset(px(offset), false);
            }
        });
    }
    scroll()
        .flex_1()
        .min_h(px(0.0))
        .element_ref(&target)
        .child(render(*node.child))
        .into_element()
}
