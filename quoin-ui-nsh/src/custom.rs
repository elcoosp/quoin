//! Custom node escape hatch: host application elements inside a quoin tree.
//!
//! Two ways in, mirroring the GPUI adapter:
//! - [`custom_element`] wraps a render closure in an [`NshCustomElement`]
//!   payload ([`quoin_ui::CustomNode`]) the renderer recognizes directly;
//! - [`register_custom_renderer`] registers a renderer for the
//!   application's own payload type, keyed by its [`TypeId`].

use nsh_core::element::AnyElement;
use quoin_ui::{CustomNode, Node};
use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The payload [`custom_element`] puts in a [`quoin_ui::Node::Custom`].
pub struct NshCustomElement {
    render: Rc<dyn Fn() -> AnyElement>,
}

impl NshCustomElement {
    /// Wraps a closure producing a native NSH element (rebuilt per render).
    #[must_use]
    pub fn new(render: impl Fn() -> AnyElement + 'static) -> Self {
        Self {
            render: Rc::new(render),
        }
    }

    pub(crate) fn render(&self) -> AnyElement {
        (self.render)()
    }
}

/// Builds a [`quoin_ui::Node::Custom`] rendering a native NSH element.
#[must_use]
pub fn custom_element(render: impl Fn() -> AnyElement + 'static) -> Node {
    Node::Custom(CustomNode {
        type_id: TypeId::of::<NshCustomElement>(),
        payload: Rc::new(NshCustomElement::new(render)),
    })
}

type CustomRenderer = Rc<dyn Fn(&dyn Any) -> AnyElement>;

thread_local! {
    static RENDERERS: RefCell<HashMap<TypeId, CustomRenderer>> = RefCell::new(HashMap::new());
}

/// Registers the renderer used for [`quoin_ui::Node::Custom`] payloads of
/// type `T`.
pub fn register_custom_renderer<T: Any>(render: impl Fn(&T) -> AnyElement + 'static) {
    RENDERERS.with(|renderers| {
        renderers.borrow_mut().insert(
            TypeId::of::<T>(),
            Rc::new(move |payload: &dyn Any| {
                payload
                    .downcast_ref::<T>()
                    .map_or_else(crate::node::empty, &render)
            }),
        );
    });
}

/// Forgets every registered custom renderer.
pub fn clear_custom_renderers() {
    RENDERERS.with(|renderers| renderers.borrow_mut().clear());
}

pub(crate) fn render_custom(node: &CustomNode) -> Option<AnyElement> {
    if node.type_id == TypeId::of::<NshCustomElement>() {
        return node
            .payload
            .downcast_ref::<NshCustomElement>()
            .map(NshCustomElement::render);
    }
    let renderer = RENDERERS.with(|renderers| renderers.borrow().get(&node.type_id).cloned());
    renderer.map(|renderer| renderer(node.payload.as_ref()))
}
