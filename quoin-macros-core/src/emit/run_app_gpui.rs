use crate::run_app::RunAppInput;
use proc_macro2::TokenStream;
use quote::quote;

#[must_use]
/// Expands `run_app!` into the GPUI application bootstrap (`main`).
pub fn emit_run_app(input: &RunAppInput) -> TokenStream {
    let component = &input.component;
    let window_opts = if let Some(expr) = &input.window_opts {
        quote! { #expr }
    } else {
        quote! { gpui::WindowOptions::default() }
    };

    quote! {
        use gpui::{AppContext, TaskExt};

        fn main() {
            quoin::launch(|app_cx: &mut gpui::App| {
                app_cx
                    .open_window(#window_opts, |window, window_cx| {
                        window_cx.new(|cx: &mut gpui::Context<#component>| {
                            let ctx: quoin::GpuiContext = cx.into();
                            ctx.set_view_update_notifier(
                                cx.weak_entity(),
                                window.to_async(cx),
                            );
                            #component::new(cx, ctx, Default::default())
                        })
                    })
                    // gpui 0.3.0 opens windows asynchronously: detach the
                    // task and log failures instead of unwrapping a Result.
                    .detach_and_log_err(app_cx);
                app_cx.activate(true);
            });
        }
    }
}
