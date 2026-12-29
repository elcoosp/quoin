//! Compile gate: a `render:`-bearing `virtual_list` on the Leptos backend
//! lowers to the scroll-driven window (Phase 1.12) — the expansion must
//! type-check against the real Leptos stack.

use quoin::prelude::*;

component! {
    VirtualListLeptos {
        state {
            rows: Vec<String> = Vec::<String>::new(),
        }
        render {
            let rows = rows.get();
            quoin_render! {
                virtual_list(items: rows, estimated_height: 32.0, render: |ix: usize| {
                    leptos::view! { <div>{rows[ix].clone()}</div> }
                })
            }
        }
    }
}

fn main() {}
