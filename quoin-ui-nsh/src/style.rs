//! Translation of [`quoin_ui::StyleCmd`] lists onto NSH `Styled` methods.
//!
//! 64 of the 66 commands are a direct `Styled` call. The remaining two
//! (`OverflowXScroll`, `OverflowYScroll`) are not styles in NSH but the
//! `scroll()` element: [`split_scroll_style`] finds them and splits a
//! `Div`'s commands into the scroll wrapper's and the content's.

use crate::theme::{font_mono, resolve_color};
use nsh_core::element::{Cursor, FontWeight, Interactive, StyleRefinement, Styled, auto, px};
use quoin_ui::{NodeFontWeight, StyleCmd};

/// The axis a `Div` scrolls along once `OverflowXScroll` /
/// `OverflowYScroll` is lifted into an NSH `scroll()` element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAxis {
    /// `OverflowXScroll`.
    X,
    /// `OverflowYScroll`.
    Y,
}

/// The result of lifting a `Div`'s overflow commands: the scroll axis (if
/// any) and the commands for each of the two elements.
#[derive(Clone, Debug, Default)]
pub struct ScrollLift {
    /// The scroll axis, when an overflow command was present. The first
    /// overflow command wins, as in the GPUI adapter.
    pub axis: Option<ScrollAxis>,
    /// Commands applied to the outer element (the `scroll()` when lifted,
    /// the `view()` otherwise).
    pub container: Vec<StyleCmd>,
    /// Commands applied to the inner content `view()`; empty when not
    /// lifted. These describe how the children lay out (flex direction,
    /// gap, alignment), which the scroll element's content view owns.
    pub content: Vec<StyleCmd>,
}

/// Splits a `Div`'s style commands into the scroll wrapper and content
/// layers. Without an overflow command everything stays on one element
/// (`axis: None`, all commands in `container`).
#[must_use]
pub fn split_scroll_style(cmds: &[StyleCmd]) -> ScrollLift {
    let axis = cmds.iter().find_map(|cmd| match cmd {
        StyleCmd::OverflowXScroll => Some(ScrollAxis::X),
        StyleCmd::OverflowYScroll => Some(ScrollAxis::Y),
        _ => None,
    });
    let mut lift = ScrollLift {
        axis,
        ..ScrollLift::default()
    };
    for cmd in cmds {
        match cmd {
            StyleCmd::OverflowXScroll | StyleCmd::OverflowYScroll => {}
            _ if axis.is_some() && lays_out_children(cmd) => lift.content.push(cmd.clone()),
            _ => lift.container.push(cmd.clone()),
        }
    }
    lift
}

/// Commands that describe how a container lays its children out, and so
/// belong on the content view inside a `scroll()` element rather than on
/// the scroll viewport itself.
fn lays_out_children(cmd: &StyleCmd) -> bool {
    matches!(
        cmd,
        StyleCmd::Flex
            | StyleCmd::FlexCol
            | StyleCmd::FlexRow
            | StyleCmd::FlexWrap
            | StyleCmd::Gap(_)
            | StyleCmd::ItemsCenter
            | StyleCmd::ItemsStart
            | StyleCmd::ItemsEnd
            | StyleCmd::JustifyCenter
            | StyleCmd::JustifyStart
            | StyleCmd::JustifyEnd
            | StyleCmd::JustifyBetween
    )
}

/// Applies a list of commands in order (later commands win, as chained
/// builder calls do).
pub fn apply_style_cmds<E: Interactive>(mut el: E, cmds: &[StyleCmd]) -> E {
    for cmd in cmds {
        el = apply_style_cmd(el, cmd);
    }
    el
}

/// Applies one command to an element.
///
/// `OverflowXScroll` / `OverflowYScroll` degrade to clipping here; a `Div`
/// lifts them into a `scroll()` before calling this
/// ([`split_scroll_style`]).
pub fn apply_style_cmd<E: Interactive>(mut el: E, cmd: &StyleCmd) -> E {
    match cmd {
        StyleCmd::Flex => el = el.flex(),
        StyleCmd::FlexCol => el = el.flex_col(),
        StyleCmd::FlexRow => el = el.flex_row(),
        StyleCmd::FlexWrap => el = el.flex_wrap(),
        StyleCmd::Flex1 => el = el.flex_1(),
        StyleCmd::ItemsCenter => el = el.items_center(),
        StyleCmd::ItemsStart => el = el.items_start(),
        StyleCmd::ItemsEnd => el = el.items_end(),
        StyleCmd::JustifyCenter => el = el.justify_center(),
        StyleCmd::JustifyStart => el = el.justify_start(),
        StyleCmd::JustifyEnd => el = el.justify_end(),
        StyleCmd::JustifyBetween => el = el.justify_between(),
        StyleCmd::Gap(v) => el = el.gap(px(*v)),
        StyleCmd::Padding(v) => el = el.p(px(*v)),
        StyleCmd::PaddingX(v) => el = el.px(px(*v)),
        StyleCmd::PaddingY(v) => el = el.py(px(*v)),
        StyleCmd::PaddingLeft(v) => el = el.pl(px(*v)),
        StyleCmd::PaddingRight(v) => el = el.pr(px(*v)),
        StyleCmd::PaddingTop(v) => el = el.pt(px(*v)),
        StyleCmd::PaddingBottom(v) => el = el.pb(px(*v)),
        StyleCmd::MarginTop(v) => el = el.mt(px(*v)),
        StyleCmd::MarginBottom(v) => el = el.mb(px(*v)),
        StyleCmd::MarginLeft(v) => el = el.ml(px(*v)),
        StyleCmd::MarginRight(v) => el = el.mr(px(*v)),
        StyleCmd::MarginLeftAuto => el = el.ml(auto()),
        StyleCmd::WidthFull => el = el.w_full(),
        StyleCmd::HeightFull => el = el.h_full(),
        StyleCmd::SizeFull => el = el.size_full(),
        StyleCmd::Width(v) => el = el.w(px(*v)),
        StyleCmd::Height(v) => el = el.h(px(*v)),
        StyleCmd::MinWidth(v) => el = el.min_w(px(*v)),
        StyleCmd::MinHeight(v) => el = el.min_h(px(*v)),
        StyleCmd::MaxWidth(v) => el = el.max_w(px(*v)),
        StyleCmd::MinHeightZero => el = el.min_h(px(0.0)),
        StyleCmd::MinWidthZero => el = el.min_w(px(0.0)),
        StyleCmd::TextSize(v) => el = el.text_size(px(*v)),
        StyleCmd::TextColor(color) => el = el.text_color(resolve_color(*color)),
        StyleCmd::TextAlignRight => el = el.text_right(),
        StyleCmd::FontWeight(weight) => el = el.font_weight(font_weight(*weight)),
        StyleCmd::FontMono => el = el.font_family(font_mono()),
        StyleCmd::Background(color) => el = el.bg(resolve_color(*color)),
        StyleCmd::BorderAll => el = el.border(px(1.0)),
        StyleCmd::BorderTop => el = el.border_t(px(1.0)),
        StyleCmd::BorderBottom => el = el.border_b(px(1.0)),
        StyleCmd::BorderLeft => el = el.border_l(px(1.0)),
        StyleCmd::BorderRight => el = el.border_r(px(1.0)),
        StyleCmd::BorderColor(color) => el = el.border_color(resolve_color(*color)),
        StyleCmd::Rounded(v) => el = el.rounded(px(*v)),
        StyleCmd::RoundedTopLeft(v) => el = el.rounded_tl(px(*v)),
        StyleCmd::RoundedFull => el = el.rounded_full(),
        StyleCmd::Absolute => el = el.absolute(),
        StyleCmd::Relative => el = el.relative(),
        StyleCmd::Top(v) => el = el.top(px(*v)),
        StyleCmd::Right(v) => el = el.right(px(*v)),
        StyleCmd::Bottom(v) => el = el.bottom(px(*v)),
        StyleCmd::Left(v) => el = el.left(px(*v)),
        StyleCmd::CursorPointer => el = el.cursor_pointer(),
        StyleCmd::CursorDefault => el = el.cursor(Cursor::Default),
        StyleCmd::OverflowHidden => el = el.overflow_hidden(),
        StyleCmd::OverflowXScroll | StyleCmd::OverflowYScroll => el = el.overflow_hidden(),
        StyleCmd::ShadowSm => el = el.shadow_sm(),
        StyleCmd::ShadowMd => el = el.shadow_md(),
        StyleCmd::ShadowLg => el = el.shadow_lg(),
        StyleCmd::Opacity(v) => el = el.opacity(*v),
        StyleCmd::Hover(cmds) => {
            let cmds = cmds.clone();
            el = el.hover(move |style| apply_style_cmds_refinement(style, &cmds));
        }
    }
    el
}

/// Applies hover commands to a [`StyleRefinement`] (state variants of
/// NSH take a refinement, not an element). Overflow commands degrade to
/// clipping and a nested `Hover` is ignored: a refinement has no state
/// variants of its own.
fn apply_style_cmds_refinement(mut style: StyleRefinement, cmds: &[StyleCmd]) -> StyleRefinement {
    for cmd in cmds {
        style = match cmd {
            StyleCmd::Flex => style.flex(),
            StyleCmd::FlexCol => style.flex_col(),
            StyleCmd::FlexRow => style.flex_row(),
            StyleCmd::FlexWrap => style.flex_wrap(),
            StyleCmd::Flex1 => style.flex_1(),
            StyleCmd::ItemsCenter => style.items_center(),
            StyleCmd::ItemsStart => style.items_start(),
            StyleCmd::ItemsEnd => style.items_end(),
            StyleCmd::JustifyCenter => style.justify_center(),
            StyleCmd::JustifyStart => style.justify_start(),
            StyleCmd::JustifyEnd => style.justify_end(),
            StyleCmd::JustifyBetween => style.justify_between(),
            StyleCmd::Gap(v) => style.gap(px(*v)),
            StyleCmd::Padding(v) => style.p(px(*v)),
            StyleCmd::PaddingX(v) => style.px(px(*v)),
            StyleCmd::PaddingY(v) => style.py(px(*v)),
            StyleCmd::PaddingLeft(v) => style.pl(px(*v)),
            StyleCmd::PaddingRight(v) => style.pr(px(*v)),
            StyleCmd::PaddingTop(v) => style.pt(px(*v)),
            StyleCmd::PaddingBottom(v) => style.pb(px(*v)),
            StyleCmd::MarginTop(v) => style.mt(px(*v)),
            StyleCmd::MarginBottom(v) => style.mb(px(*v)),
            StyleCmd::MarginLeft(v) => style.ml(px(*v)),
            StyleCmd::MarginRight(v) => style.mr(px(*v)),
            StyleCmd::MarginLeftAuto => style.ml(auto()),
            StyleCmd::WidthFull => style.w_full(),
            StyleCmd::HeightFull => style.h_full(),
            StyleCmd::SizeFull => style.size_full(),
            StyleCmd::Width(v) => style.w(px(*v)),
            StyleCmd::Height(v) => style.h(px(*v)),
            StyleCmd::MinWidth(v) => style.min_w(px(*v)),
            StyleCmd::MinHeight(v) => style.min_h(px(*v)),
            StyleCmd::MaxWidth(v) => style.max_w(px(*v)),
            StyleCmd::MinHeightZero => style.min_h(px(0.0)),
            StyleCmd::MinWidthZero => style.min_w(px(0.0)),
            StyleCmd::TextSize(v) => style.text_size(px(*v)),
            StyleCmd::TextColor(color) => style.text_color(resolve_color(*color)),
            StyleCmd::TextAlignRight => style.text_right(),
            StyleCmd::FontWeight(weight) => style.font_weight(font_weight(*weight)),
            StyleCmd::FontMono => style.font_family(font_mono()),
            StyleCmd::Background(color) => style.bg(resolve_color(*color)),
            StyleCmd::BorderAll => style.border(px(1.0)),
            StyleCmd::BorderTop => style.border_t(px(1.0)),
            StyleCmd::BorderBottom => style.border_b(px(1.0)),
            StyleCmd::BorderLeft => style.border_l(px(1.0)),
            StyleCmd::BorderRight => style.border_r(px(1.0)),
            StyleCmd::BorderColor(color) => style.border_color(resolve_color(*color)),
            StyleCmd::Rounded(v) => style.rounded(px(*v)),
            StyleCmd::RoundedTopLeft(v) => style.rounded_tl(px(*v)),
            StyleCmd::RoundedFull => style.rounded_full(),
            StyleCmd::Absolute => style.absolute(),
            StyleCmd::Relative => style.relative(),
            StyleCmd::Top(v) => style.top(px(*v)),
            StyleCmd::Right(v) => style.right(px(*v)),
            StyleCmd::Bottom(v) => style.bottom(px(*v)),
            StyleCmd::Left(v) => style.left(px(*v)),
            StyleCmd::CursorPointer => style.cursor_pointer(),
            StyleCmd::CursorDefault => style.cursor(Cursor::Default),
            StyleCmd::OverflowHidden | StyleCmd::OverflowXScroll | StyleCmd::OverflowYScroll => {
                style.overflow_hidden()
            }
            StyleCmd::ShadowSm => style.shadow_sm(),
            StyleCmd::ShadowMd => style.shadow_md(),
            StyleCmd::ShadowLg => style.shadow_lg(),
            StyleCmd::Opacity(v) => style.opacity(*v),
            StyleCmd::Hover(_) => style,
        };
    }
    style
}

fn font_weight(weight: NodeFontWeight) -> FontWeight {
    match weight {
        NodeFontWeight::Thin => FontWeight::THIN,
        NodeFontWeight::Light => FontWeight::LIGHT,
        NodeFontWeight::Normal => FontWeight::NORMAL,
        NodeFontWeight::Medium => FontWeight::MEDIUM,
        NodeFontWeight::Semibold => FontWeight::SEMIBOLD,
        NodeFontWeight::Bold => FontWeight::BOLD,
    }
}

#[cfg(test)]
mod tests {
    use super::{ScrollAxis, lays_out_children, split_scroll_style};
    use quoin_ui::StyleCmd;

    #[test]
    fn without_overflow_all_commands_stay_on_the_container() {
        let cmds = vec![
            StyleCmd::FlexCol,
            StyleCmd::Gap(8.0),
            StyleCmd::Padding(12.0),
        ];
        let lift = split_scroll_style(&cmds);
        assert_eq!(lift.axis, None);
        assert_eq!(lift.container.len(), 3);
        assert!(lift.content.is_empty());
    }

    #[test]
    fn vertical_overflow_lifts_to_a_scroll_element() {
        let cmds = vec![
            StyleCmd::FlexCol,
            StyleCmd::Flex1,
            StyleCmd::MinHeightZero,
            StyleCmd::Gap(4.0),
            StyleCmd::OverflowYScroll,
        ];
        let lift = split_scroll_style(&cmds);
        assert_eq!(lift.axis, Some(ScrollAxis::Y));
        // The overflow command is consumed by the element itself.
        assert!(
            !lift
                .container
                .iter()
                .any(|c| matches!(c, StyleCmd::OverflowYScroll))
        );
        assert!(
            !lift
                .content
                .iter()
                .any(|c| matches!(c, StyleCmd::OverflowYScroll))
        );
        // Flex sizing stays on the scroll wrapper; child layout moves in.
        assert!(lift.container.iter().any(|c| matches!(c, StyleCmd::Flex1)));
        assert!(
            lift.container
                .iter()
                .any(|c| matches!(c, StyleCmd::MinHeightZero))
        );
        assert!(lift.content.iter().any(|c| matches!(c, StyleCmd::FlexCol)));
        assert!(lift.content.iter().any(|c| matches!(c, StyleCmd::Gap(_))));
    }

    #[test]
    fn horizontal_overflow_selects_the_horizontal_axis() {
        let lift = split_scroll_style(&[StyleCmd::FlexRow, StyleCmd::OverflowXScroll]);
        assert_eq!(lift.axis, Some(ScrollAxis::X));
        assert!(lift.content.iter().any(|c| matches!(c, StyleCmd::FlexRow)));
    }

    #[test]
    fn the_first_overflow_command_wins() {
        let lift = split_scroll_style(&[StyleCmd::OverflowXScroll, StyleCmd::OverflowYScroll]);
        assert_eq!(lift.axis, Some(ScrollAxis::X));
    }

    #[test]
    fn visual_commands_stay_on_the_scroll_wrapper() {
        let cmds = [
            StyleCmd::Padding(8.0),
            StyleCmd::Background(quoin_ui::TextColor::Hex(0xffffff)),
            StyleCmd::BorderAll,
            StyleCmd::Rounded(6.0),
            StyleCmd::OverflowYScroll,
        ];
        let lift = split_scroll_style(&cmds);
        for cmd in &cmds[..4] {
            let debug = format!("{cmd:?}");
            assert!(lift.container.iter().any(|c| format!("{c:?}") == debug));
            assert!(!lift.content.iter().any(|c| format!("{c:?}") == debug));
        }
    }

    #[test]
    fn child_layout_commands_are_the_flex_and_gap_family() {
        assert!(lays_out_children(&StyleCmd::FlexCol));
        assert!(lays_out_children(&StyleCmd::Gap(2.0)));
        assert!(lays_out_children(&StyleCmd::JustifyBetween));
        assert!(!lays_out_children(&StyleCmd::Padding(4.0)));
        assert!(!lays_out_children(&StyleCmd::Flex1));
    }
}
