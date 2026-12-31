//! Native Shell (NSH) renderer for [`quoin_ui::Node`] trees.
//!
//! This crate is the NSH counterpart of `quoin-ui-gpui`: it walks a
//! framework-agnostic [`quoin_ui::Node`] tree and materializes `nsh_core`
//! elements. Unlike GPUI it keeps no per-id adapter state: NSH owns widget
//! state in its retained tree, and a node's `id` becomes the element's
//! reconciliation [key](nsh_core::element::Element::key) so focus, scroll and
//! input state survive a rebuild of the tree.
//!
//! # Entry points
//!
//! - [`render`] translates one [`quoin_ui::Node`] into an
//!   [`AnyElement`](nsh_core::element::AnyElement).
//! - `quoin_nsh::panel(|| node)` wraps that in a `dynamic` region that
//!   rebuilds the tree whenever an NSH signal read while building it
//!   changes.
//! - [`register_icon`] fills the name → image table backing
//!   [`quoin_ui::Node::Icon`] (NSH has no icon registry of its own).
//! - [`custom_element`] / [`register_custom_renderer`] host application
//!   elements inside the tree through [`quoin_ui::Node::Custom`].
//!
//! # Style translation
//!
//! The 66 [`quoin_ui::StyleCmd`] variants map one-to-one onto `Styled`
//! methods ([`style::apply_style_cmd`]); the two scroll commands are the
//! exception: NSH has no overflow scrolling style, so a `Div` carrying
//! `OverflowXScroll` / `OverflowYScroll` is re-shaped into a `scroll()`
//! element around its content ([`style::split_scroll_style`]).
//!
//! # Threading
//!
//! Handlers and registries are UI-thread (`Rc`, `thread_local`) like
//! [`quoin_ui::NodeHandler`]. Every call must run on the NSH engine thread,
//! where the reactive runtime is entered.

mod custom;
mod icons;
mod input;
mod node;
mod style;
mod theme;
mod widgets;

pub use custom::{
    NshCustomElement, clear_custom_renderers, custom_element, register_custom_renderer,
};
pub use icons::{clear_icons, register_icon, register_icons};
pub use input::NshInputValues;
pub use node::render;
pub use style::{ScrollAxis, ScrollLift, apply_style_cmd, apply_style_cmds, split_scroll_style};
pub use theme::{resolve_color, theme_color};
