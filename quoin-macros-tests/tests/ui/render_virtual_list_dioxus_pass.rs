//! Compile gate: a `render:`-bearing `virtual_list` on the Dioxus backend
//! lowers to the scroll-driven window (Phase 1.12) — the expansion must
//! type-check against the real Dioxus stack.

use quoin::prelude::*;

component! {
    VirtualListDioxus {
        state {
            rows: Vec<String> = Vec::<String>::new(),
        }
        render {
            let rows = rows.get();
            quoin_render! {
                virtual_list(items: rows, estimated_height: 32.0, render: |ix: usize| {
                    dioxus::prelude::rsx! { div { {rows[ix].clone()} } }
                })
            }
        }
    }
}

fn main() {}
