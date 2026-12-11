use gpui_kit::{App, AppContext, Context, TaskExt, WindowOptions};
use quoin::prelude::*;
use ucp_lib::MiniDevtools;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|app_cx: &mut App| {
            gpui_kit::init(app_cx);

            gpui_kit::open_window(
                WindowOptions::default(),
                app_cx,
                |window, window_cx| {
                    let mini_devtools = window_cx.new(|cx: &mut Context<MiniDevtools>| {
                        let ctx: GpuiContext = cx.into();
                        ctx.set_view_update_notifier(cx.weak_entity(), window.to_async(cx));
                        MiniDevtools::new(cx, ctx, Default::default())
                    });

                    window_cx.new(|cx| gpui_kit::component::Root::new(mini_devtools, window, cx))
                },
            )
            .detach_and_log_err(app_cx);
            app_cx.activate(true);
        });
}
