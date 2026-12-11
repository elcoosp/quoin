//! Procedural macros for the quoin ecosystem.
//!
//! All parsing and code generation lives in [`quoin_macros_core`]; this crate
//! is the `proc_macro` boundary that exports the public macros:
//! `component!`, `quoin_render!`, `quoin_element!`, `effect!`, and `run_app!`.

use proc_macro::TokenStream;
use quoin_macros_core::emit::FrameworkEmitter;

// The backend dispatch selects exactly one framework: enabling two framework
// features on `quoin-macros` (or the `quoin` facade) is a configuration error.
// The diagnostic lives at the expansion site now — `quoin_macros_core::emit`'s
// combined-features fallback expands every macro to a named `compile_error!`
// instead of silently picking a backend — so tooling builds that unify
// several framework features (workspace-wide clippy/tests) still compile this
// crate, while an actual macro invocation keeps failing loudly.

const fn emitter() -> quoin_macros_core::emit::Emitter {
    quoin_macros_core::emit::Emitter
}

/// Rewrite every generated token's span to this invocation's call site.
///
/// `quoin_macros_core` is a regular library dependency of this proc-macro
/// crate, so spans created inside it (via `Span::call_site()` in emitter
/// code) resolve to quoin-macros-core's own source files. When those
/// tokens land in a user crate, newer rustc versions reject the foreign
/// byte ranges (`byte range starts at N but ends at 0` proc-macro
/// panics). Normalizing at the boundary — where `call_site()` is this
/// invocation in the user's crate — keeps every span resolvable.
/// Diagnostics point at the macro call instead of sub-spans; acceptable
/// trade-off for expansions that compile everywhere.

/// Emit `ts` as compiler tokens via a string round trip at the
/// `proc_macro` level. Spans created inside quoin-macros-core point
/// into its own source files; returning them (even re-parsed as
/// proc-macro2 fallback tokens) makes newer rustc panic during
/// expansion conversion (`byte range starts at N but ends at 0`).
/// Reparsing directly as `proc_macro::TokenStream` yields compiler
/// spans that convert cleanly. Diagnostics lose sub-span precision.
fn emit_tokens(ts: proc_macro2::TokenStream) -> TokenStream {
    let call_site = proc_macro2::Span::call_site();
    fn normalize(
        ts: proc_macro2::TokenStream,
        call_site: proc_macro2::Span,
    ) -> proc_macro2::TokenStream {
        ts.into_iter()
            .map(|tt| match tt {
                proc_macro2::TokenTree::Group(g) => {
                    let mut g2 =
                        proc_macro2::Group::new(g.delimiter(), normalize(g.stream(), call_site));
                    g2.set_span(call_site);
                    proc_macro2::TokenTree::Group(g2)
                }
                proc_macro2::TokenTree::Ident(mut i) => {
                    i.set_span(call_site);
                    i.into()
                }
                proc_macro2::TokenTree::Punct(mut p) => {
                    p.set_span(call_site);
                    p.into()
                }
                proc_macro2::TokenTree::Literal(mut l) => {
                    l.set_span(call_site);
                    l.into()
                }
            })
            .collect()
    }
    normalize(ts, call_site).into()
}

#[proc_macro]
/// Defines a framework-agnostic reactive component.
///
/// # Syntax
///
/// ```ignore
/// component! {
///     pub MyComponent {
///         props { title: String = "".into() }
///         state { count: u32 = 0 }
///         render { ... }
///     }
/// }
/// ```
///
/// # Framework output
/// - **GPUI**: Generates a struct with a `Render` impl.
/// - **Leptos**: Generates a `#[component]` function.
/// - **Dioxus**: Generates a `#[component]` function.
pub fn component(input: TokenStream) -> TokenStream {
    let ast = match syn::parse::<quoin_macros_core::parse::ComponentAst>(input) {
        Ok(ast) => ast,
        Err(e) => return e.to_compile_error().into(),
    };
    emit_tokens(emitter().emit_component(&ast))
}

#[proc_macro]
/// Declarative UI macro with Tailwind-like syntax.
///
/// Supports elements (`div`, `button`, etc.), special components
/// (`tabs`, `data_table`, ...), `if`/`for` control flow, and expressions.
///
/// # Example
///
/// ```ignore
/// quoin_render! {
///     div(class: "flex p-4") {
///         "Hello"
///         if[show] { "World" }
///     }
/// }
/// ```
pub fn quoin_render(input: TokenStream) -> TokenStream {
    let ast = match syn::parse::<quoin_macros_core::render_ast::RenderNode>(input) {
        Ok(ast) => ast,
        Err(e) => return e.to_compile_error().into(),
    };
    if std::env::var("QUOIN_DEBUG_EXPAND").is_ok() {
        let out = emitter().emit_render(&ast);
        let msg = format!("QUOIN_DEBUG_EXPANSION: {out}");
        let e = syn::Error::new(proc_macro2::Span::call_site(), msg);
        return e.to_compile_error().into();
    }
    emit_tokens(emitter().emit_render(&ast))
}

#[proc_macro]
/// Define a custom element with typed props and a render closure.
///
/// # Example
///
/// ```ignore
/// quoin_element!("my-widget", { width: u32 }, |props| quoin_render! { div { "w" } });
/// ```
pub fn quoin_element(input: TokenStream) -> TokenStream {
    let def = match syn::parse::<quoin_macros_core::custom_element::CustomElementDef>(input) {
        Ok(def) => def,
        Err(e) => return e.to_compile_error().into(),
    };
    emit_tokens(quoin_macros_core::custom_element::expand_custom_element(
        def,
    ))
}

#[proc_macro]
/// Reactive side effect with optional cleanup.
///
/// # Syntax
///
/// ```ignore
/// effect! { deps: [count], run: || println!("{}", count.get()) }
/// effect! { deps: [query], run: || fetch(), cleanup: || cancel() }
/// ```
pub fn effect(input: TokenStream) -> TokenStream {
    let eff = match syn::parse::<quoin_macros_core::effect::Effect>(input) {
        Ok(eff) => eff,
        Err(e) => return e.to_compile_error().into(),
    };
    emit_tokens(emitter().emit_effect(&eff))
}

#[proc_macro]
/// Bootstrap an application with a single line.
///
/// # Example
///
/// ```ignore
/// run_app!(MyComponent);
/// run_app!(MyComponent, window_opts: custom_window_options);
/// ```
pub fn run_app(input: TokenStream) -> TokenStream {
    let ast = match syn::parse::<quoin_macros_core::run_app::RunAppInput>(input) {
        Ok(ast) => ast,
        Err(e) => return e.to_compile_error().into(),
    };
    emit_tokens(emitter().emit_run_app(&ast))
}
