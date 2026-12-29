use crate::emit::common::{find_arg_expr, find_arg_f32};
use crate::render_ast::Element;
use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::bindings::next_extract_id;
use super::emit_node;

// True virtualization (`Phase 1.12`): when the shared contract's `render:`
// closure is present, the emitter lowers to a scroll-driven window over the
// item range — one scroll listener feeding a scroll-top signal, the window
// math in `quoin_core::virtual_list`, and spacer divs keeping the scroll
// track the full list's height. Without a `render:` closure the historical
// static-children stub stays in place (expansion-compat, no consumer yet).
pub(crate) fn emit_virtual_list(
    el: &Element,
    bindings: &mut Vec<TokenStream>,
    inside_for: bool,
) -> TokenStream {
    if let (Some(render_expr), Some(items_expr)) =
        (find_arg_expr(el, "render"), find_arg_expr(el, "items"))
    {
        return emit_windowed(el, render_expr, items_expr, bindings);
    }

    let estimated_height = find_arg_f32(el, "estimated_height");
    let children_tokens: Vec<TokenStream> = el
        .children
        .iter()
        .map(|c| emit_node(c, bindings, inside_for))
        .collect();

    let style = match estimated_height {
        Some(h) => format!("overflow-y: auto; height: {h}px"),
        None => "overflow-y: auto".to_string(),
    };
    quote! { <div style=#style> #(#children_tokens)* </div> }
}

/// `virtual_list(items: .., estimated_height: .., render: |ix| ..)` — a
/// scroll container that only renders the rows inside the viewport.
fn emit_windowed(
    el: &Element,
    render_expr: &syn::Expr,
    items_expr: &syn::Expr,
    bindings: &mut Vec<TokenStream>,
) -> TokenStream {
    let row_h = find_arg_f32(el, "estimated_height").unwrap_or(32.0);
    let row_h_lit = Literal::f64_suffixed(f64::from(row_h));
    let explicit_height = find_arg_f32(el, "height");
    // Before the first scroll event the handler has not measured the
    // container; a conservative page of 10 rows seeds the window.
    let initial_viewport = f64::from(explicit_height.unwrap_or(row_h * 10.0));
    let initial_viewport_lit = Literal::f64_suffixed(initial_viewport);

    let style = match explicit_height {
        Some(h) => format!("overflow-y: auto; height: {h}px"),
        None => "overflow-y: auto".to_string(),
    };

    let id = next_extract_id();
    let count_name = quote::format_ident!("__quoin_vl_count_{}", id);
    let scroll_name = quote::format_ident!("__quoin_vl_scroll_{}", id);
    let viewport_name = quote::format_ident!("__quoin_vl_viewport_{}", id);
    let on_scroll_name = quote::format_ident!("__quoin_vl_onscroll_{}", id);

    bindings.push(quote! {
        let #count_name: usize = (#items_expr).len();
        let #scroll_name = leptos::prelude::RwSignal::new(0.0_f64);
        let #viewport_name = leptos::prelude::RwSignal::new(#initial_viewport_lit);
        let #on_scroll_name = move |__quoin_ev: leptos::ev::Event| {
            let __quoin_target: leptos::web_sys::Element =
                leptos::prelude::event_target(&__quoin_ev);
            #scroll_name.set(f64::from(__quoin_target.scroll_top()));
            #viewport_name.set(f64::from(__quoin_target.client_height()));
        };
    });

    quote! {
        <div style=#style on:scroll=#on_scroll_name>
            {move || {
                let __quoin_win = ::quoin::virtual_list::visible_range(
                    #scroll_name.get(),
                    #viewport_name.get(),
                    #row_h_lit,
                    #count_name,
                );
                let (__quoin_top, __quoin_bottom) = ::quoin::virtual_list::spacer_offsets(
                    &__quoin_win,
                    #row_h_lit,
                    #count_name,
                );
                // The render closure is inlined at its call site (rather than
                // hoisted) so its captures stay inside this reactive closure —
                // hoisting a `move` closure would make the enclosing component
                // render closure `FnOnce`.
                let __quoin_rows = __quoin_win
                    .map(|__quoin_ix| (#render_expr)(__quoin_ix))
                    .collect::<Vec<_>>();
                leptos::view! {
                    <div style=format!("height: {}px", __quoin_top)></div>
                    {__quoin_rows}
                    <div style=format!("height: {}px", __quoin_bottom)></div>
                }
            }}
        </div>
    }
}
