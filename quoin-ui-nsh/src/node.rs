//! [`quoin_ui::Node`] → NSH element dispatch.

use crate::custom::render_custom;
use crate::style::{ScrollAxis, apply_style_cmds, split_scroll_style};
use crate::theme::resolve_color;
use crate::widgets;
use nsh_core::element::{
    AnyElement, Element, ElementRef, Interactive, IntoElement, MouseEvent, ParentElement, Styled,
    element_ref, px, scroll, set_clipboard_text, svg, text, view,
};
use quoin_ui::{DivNode, Node, NodeEnv, NodeEventCtx, NodeHandler, StyledRun, TextColor};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static INPUT_REFS: RefCell<HashMap<String, ElementRef>> = RefCell::new(HashMap::new());
    static LIST_REFS: RefCell<HashMap<String, ElementRef>> = RefCell::new(HashMap::new());
}

/// The `ElementRef` kept for input `id` across renders.
pub(crate) fn input_ref(id: &str) -> ElementRef {
    INPUT_REFS.with(|refs| {
        *refs
            .borrow_mut()
            .entry(id.to_owned())
            .or_insert_with(element_ref)
    })
}

/// The `ElementRef` kept for virtual list `id` across renders.
pub(crate) fn list_ref(id: &str) -> ElementRef {
    LIST_REFS.with(|refs| {
        *refs
            .borrow_mut()
            .entry(id.to_owned())
            .or_insert_with(element_ref)
    })
}

pub(crate) fn empty() -> AnyElement {
    view().into_element()
}

/// The platform capabilities handed to quoin handlers: the NSH clipboard,
/// URL opening and the adapter's mirrored input values.
struct NshEnv;

impl NodeEnv for NshEnv {
    fn write_clipboard(&mut self, text: &str) {
        let _ = set_clipboard_text(text.to_owned());
    }

    fn open_url(&mut self, url: &str) {
        let _ = nsh_core::element::open_url(url.to_owned());
    }

    fn input_value(&self, id: &str) -> Option<String> {
        crate::input::live_value(id)
    }
}

/// Runs a [`NodeHandler`] with a fresh NSH-backend [`NodeEventCtx`].
pub(crate) fn run_handler(handler: &NodeHandler) {
    let mut env = NshEnv;
    let mut ctx = NodeEventCtx {
        env: Some(&mut env),
    };
    handler(&mut ctx);
}

/// Renders a [`quoin_ui::Node`] tree into an NSH element.
///
/// A node's stable `id`, where it has one, becomes the element's
/// reconciliation key, so rebuilding the tree (in a `dynamic` region) keeps
/// focus, scroll and input state of elements whose id did not change.
#[must_use]
pub fn render(node: Node) -> AnyElement {
    match node {
        Node::Div(div) => render_div(div),
        Node::Text(t) => text(t.text).into_element(),
        Node::StyledText(styled) => render_styled_text(&styled.text, &styled.runs),
        Node::Icon(icon) => render_icon(&icon.name, 16.0),
        Node::Button(button) => widgets::render_button(button),
        Node::Input(input) => widgets::render_input(input),
        Node::TabBar(tabs) => widgets::render_tab_bar(tabs),
        Node::Table(table) => widgets::render_table(table),
        Node::VirtualList(list) => widgets::render_virtual_list(list),
        Node::Clipboard(clipboard) => widgets::render_clipboard(clipboard),
        Node::Custom(custom) => render_custom(&custom).unwrap_or_else(empty),
        Node::ScrollRestoration(restore) => widgets::render_scroll_restoration(restore),
    }
}

/// Renders an icon by name from the [`crate::register_icon`] table at
/// `size` points; an unregistered name renders as an empty box of that
/// size.
pub(crate) fn render_icon(name: &str, size: f32) -> AnyElement {
    match crate::icons::icon_src(name) {
        Some(src) => svg(src).size(px(size)).into_element(),
        None => view().size(px(size)).into_element(),
    }
}

fn render_div(div: DivNode) -> AnyElement {
    let children: Vec<AnyElement> = div.children.iter().cloned().map(render).collect();
    let lift = split_scroll_style(&div.style.cmds);
    match lift.axis {
        None => {
            let el = apply_style_cmds(view(), &lift.container);
            let el = wire_div(el, &div);
            el.child(children).into_element()
        }
        Some(axis) => {
            let mut wrapper = scroll();
            if axis == ScrollAxis::X {
                wrapper = wrapper.horizontal();
            }
            // Rule: a lifted scroll pane fills its flex parent and may shrink
            // below its content, or the drawer it sits in never scrolls.
            let wrapper = apply_style_cmds(wrapper.flex_1().min_h(px(0.0)), &lift.container);
            let wrapper = wire_div(wrapper, &div);
            let content = apply_style_cmds(view(), &lift.content).child(children);
            wrapper.child(content).into_element()
        }
    }
}

/// Attaches a div's identity and events to the element that plays its role
/// (the view itself, or the scroll wrapper when overflow was lifted).
fn wire_div<E>(mut el: E, div: &DivNode) -> E
where
    E: Interactive + Element + ParentElement,
{
    if let Some(id) = &div.id {
        el = el.key(id.clone()).test_id(id);
    }
    if div.track_focus {
        el = el.focusable(true);
    }
    if let Some(handler) = div.on_click.clone().or_else(|| div.on_mouse_down.clone()) {
        el = el.on_press(move || run_handler(&handler));
    }
    if let Some(handler) = div.on_mouse_move.clone() {
        el = el.on_mouse_move(move |_: &MouseEvent| run_handler(&handler));
    }
    el
}

fn render_styled_text(content: &str, runs: &[StyledRun]) -> AnyElement {
    if runs.is_empty() {
        return text(content.to_owned()).into_element();
    }
    let mut el = text(content.to_owned());
    for (chunk, fg, bg) in split_runs(content, runs) {
        let mut span = text(chunk);
        if let Some(fg) = fg {
            span = span.text_color(resolve_color(fg));
        }
        if let Some(bg) = bg {
            span = span.bg(resolve_color(bg));
        }
        el = el.child(span);
    }
    el.into_element()
}

/// Slices `content` into the runs' character counts. A run shorter than its
/// declared `len` ends at the end of the text; text after the last run is
/// returned unstyled.
pub(crate) fn split_runs(
    content: &str,
    runs: &[StyledRun],
) -> Vec<(String, Option<TextColor>, Option<TextColor>)> {
    let mut out = Vec::new();
    let mut chars = content.chars();
    for run in runs {
        let piece: String = chars.by_ref().take(run.len).collect();
        if piece.is_empty() {
            break;
        }
        out.push((piece, run.color, run.bg));
    }
    let rest: String = chars.collect();
    if !rest.is_empty() {
        out.push((rest, None, None));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::split_runs;
    use quoin_ui::{StyleCmd, StyledRun, TextColor};

    #[test]
    fn runs_partition_the_text_by_character_count() {
        let runs = vec![
            StyledRun::fg(3, TextColor::Hex(0xff0000)),
            StyledRun::fg_bg(2, TextColor::Hex(0x00ff00), TextColor::Hex(0x0000ff)),
        ];
        let parts = split_runs("abcdefg", &runs);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].0, "abc");
        assert_eq!(parts[0].1, Some(TextColor::Hex(0xff0000)));
        assert_eq!(parts[1].0, "de");
        assert_eq!(parts[1].2, Some(TextColor::Hex(0x0000ff)));
        assert_eq!(parts[2].0, "fg");
        assert_eq!(parts[2].1, None);
    }

    #[test]
    fn runs_count_characters_not_bytes() {
        let runs = vec![StyledRun::fg(2, TextColor::Hex(0xffffff))];
        let parts = split_runs("ééé", &runs);
        assert_eq!(parts[0].0, "éé");
        assert_eq!(parts[1].0, "é");
    }

    #[test]
    fn empty_runs_leave_the_whole_text_plain() {
        let parts = split_runs("hello", &[]);
        assert_eq!(parts, vec![("hello".to_owned(), None, None)]);
    }

    #[test]
    fn style_cmd_is_cloneable_for_the_scroll_split() {
        let cmd = StyleCmd::Gap(4.0);
        let copy = cmd.clone();
        assert!(matches!(copy, StyleCmd::Gap(_)));
    }
}
