//! Native Shell (NSH) adapter for quoin — reactive signals and async execution.
//!
//! This crate implements [`ReactiveContext`] for the [Native Shell](https://nsh.dev/)
//! engine, letting framework-agnostic quoin hooks and state run inside NSH Rust
//! components. NSH owns the reactive graph (a Solid-style graph in `nsh-core`)
//! and the render loop (the engine's commit), so the adapter only bridges
//! handles:
//!
//! | Type | Role |
//! |------|------|
//! | [`NshContext`] | A zero-sized context. Creates signals in NSH's graph. |
//! | [`NshSignal<T>`] | A `Copy` handle to an NSH `Signal<T>` (see notes below). |
//! | [`NshExecutor`] | Spawns tasks on the engine thread (`nsh_core::element::spawn`). |
//! | [`NshJoinHandle<T>`] | `Send + Sync` handle (await / abort / detach / abort-on-drop). |
//!
//! # Creating a Context
//!
//! [`NshContext::new`] must be called where an NSH reactive owner is current
//! (a component's view, an effect, a task): the signals it makes belong to
//! that owner and are disposed with it.
//!
//! ```ignore
//! #[nsh_core::element::component]
//! fn Panel(props: PanelProps, cx: Scope<NoEvent>) -> impl IntoElement {
//!     let quoin = NshContext::new();
//!     let count = quoin.create_signal(0_u32);
//!     // ...
//! }
//! ```
//!
//! # Signal Threading Model
//!
//! NSH signals are `Copy` handles into the graph entered on the engine thread
//! ([`nsh_core::element::Runtime::enter`]). They are structurally `Send` and
//! `Sync`, so [`NshSignal<T>`] satisfies quoin's bounds without a wrapper, but
//! **every read and write must run on the engine thread**: outside an entered
//! runtime NSH panics (`no reactive runtime`). This is the same failure mode
//! as the Leptos adapter's `SendWrapper`: a panic, never UB. Work off the
//! engine thread communicates results back through channels, then writes the
//! signal from a task spawned on the engine thread.
//!
//! # Async Executor
//!
//! [`NshExecutor::spawn`] runs the future on the engine thread via
//! `nsh_core::element::spawn`, so a task can read and write NSH signals
//! directly. CPU/IO work stays off the engine thread through
//! [`NshExecutor::spawn_background`] (tokio task pool) and
//! [`NshExecutor::spawn_blocking`] (blocking pool); both hand their result
//! back to the engine thread.
//!
//! Every spawned future is wrapped in `futures::future::Abortable`: `abort`
//! stops it at its next suspension point and dropping the handle without
//! detaching cancels it. The handle is `Send + Sync` (an `AbortHandle` plus a
//! oneshot channel), although `spawn` itself may only be called on the engine
//! thread.
//!
//! # Global State (Reactive Owner Tree)
//!
//! `provide_global` stores the [`NshSignal`] with NSH's `provide_context`
//! (scoped to the current owner and its descendants), and `use_global`
//! retrieves it with `use_context`. Every holder shares the same underlying
//! NSH signal, so writes are visible everywhere.

use futures_channel::oneshot;
use futures_util::future::{AbortHandle, Abortable};
use quoin_core::{Executor, RawTask, ReactiveContext, SharedJoinHandle, Signal as QuoinSignal};
use std::future::Future;

/// NSH reactive context.
///
/// Create with [`NshContext::new`] inside an NSH component, effect or task.
#[derive(Clone, Default)]
pub struct NshContext;

impl NshContext {
    /// Creates a fresh context. Call where an NSH reactive owner is current
    /// so the signals the context makes belong to it.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ReactiveContext for NshContext {
    type Signal<T: Clone + Send + 'static> = NshSignal<T>;
    type Executor = NshExecutor;

    fn create_signal<T: Clone + Send + 'static>(&self, initial: T) -> Self::Signal<T> {
        // `signal_with(.., Never)` drops the `T: PartialEq` bound of
        // `nsh_core::element::signal`.
        NshSignal {
            inner: nsh_core::element::signal_with(initial, nsh_core::element::SignalEquals::Never),
        }
    }

    fn executor(&self) -> Self::Executor {
        NshExecutor
    }

    fn request_update(&self) {
        // NSH reactivity is automatic: writing a signal schedules what read it.
    }

    fn provide_global<T: Clone + Send + Sync + 'static>(&self, value: T) {
        nsh_core::element::provide_context(self.create_signal(value));
    }

    fn use_global<T: Clone + 'static + Send + Sync>(&self) -> Option<Self::Signal<T>> {
        nsh_core::element::use_context::<NshSignal<T>>()
    }
}

/// NSH-backed reactive signal.
///
/// A `Copy` handle into the engine's reactive graph. Reads subscribe the
/// running NSH computation (a `dynamic` region, a binding or an effect), and
/// writes notify it. Must be used on the engine thread.
#[derive(Clone, Copy)]
pub struct NshSignal<T: 'static> {
    inner: nsh_core::element::Signal<T>,
}

impl<T: 'static> NshSignal<T> {
    /// Wraps an existing NSH signal so NSH bindings and quoin consumers read
    /// the same cell.
    #[must_use]
    pub const fn from_nsh(inner: nsh_core::element::Signal<T>) -> Self {
        Self { inner }
    }

    /// The underlying NSH signal, for bindings that take NSH handles directly.
    #[must_use]
    pub const fn as_nsh(&self) -> nsh_core::element::Signal<T> {
        self.inner
    }
}

impl<T: Clone + 'static> QuoinSignal<T> for NshSignal<T> {
    fn get(&self) -> T {
        self.inner.get()
    }

    fn with<U>(&self, f: impl FnOnce(&T) -> U) -> U {
        self.inner.with(f)
    }

    fn set(&self, value: T) {
        self.inner.set(value);
    }

    fn update(&self, f: impl FnOnce(&mut T)) {
        self.inner.update(f);
    }
}

impl<T: 'static> std::fmt::Debug for NshSignal<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("NshSignal").field(&self.inner).finish()
    }
}

/// NSH async executor.
///
/// `spawn` runs tasks on the engine thread (`nsh_core::element::spawn`). The
/// background/blocking variants move CPU or IO work to NSH's tokio pools and
/// deliver the result back to the engine thread.
#[derive(Clone, Default)]
pub struct NshExecutor;

impl NshExecutor {
    /// Runs a `Send` future on NSH's background task pool
    /// (`nsh_core::element::background`) and resolves when it finishes.
    ///
    /// Aborting or dropping the handle stops waiting for the result; the
    /// background task itself is not cancelled.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_background<F>(&self, future: F) -> NshJoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        spawn_engine(async move { nsh_core::element::background(future).await.ok() })
    }

    /// Runs blocking `f` on NSH's blocking pool (`nsh_core::element::blocking`)
    /// and resolves with its value. A panic in `f` resolves the handle as
    /// cancelled (the join error carries no value).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_blocking<F, T>(&self, f: F) -> NshJoinHandle<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        spawn_engine(async move { nsh_core::element::blocking(f).await.ok() })
    }
}

impl Executor for NshExecutor {
    type JoinHandle<T: Send + 'static> = NshJoinHandle<T>;

    fn spawn<F>(&self, future: F) -> Self::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        spawn_engine(async move { Some(future.await) })
    }
}

/// Spawns `future` on the engine thread and delivers `Some(output)` to the
/// returned handle. `None` drops the sender, which awaits as cancelled.
fn spawn_engine<F, T>(future: F) -> NshJoinHandle<T>
where
    F: Future<Output = Option<T>> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    let (abort_handle, registration) = AbortHandle::new_pair();
    // The engine task is `!Send` (it runs on the engine thread), yet the
    // wrapped future is `Send`, so a handle can abort it from any thread.
    nsh_core::element::spawn(async move {
        if let Ok(Some(output)) = Abortable::new(future, registration).await {
            let _ = tx.send(output);
        }
    });
    SharedJoinHandle::new(NshAbortTask(abort_handle), rx)
}

/// The [`RawTask`] half of [`NshJoinHandle`]: cancellation goes through an
/// `AbortHandle`, which any thread may call; the engine task observes it at
/// its next poll.
#[derive(Debug)]
pub struct NshAbortTask(AbortHandle);

impl RawTask for NshAbortTask {
    fn abort(&self) {
        self.0.abort();
    }

    fn detach(&self) {
        // The engine task is independent of this handle; nothing to release.
    }
}

/// A handle to a task spawned by [`NshExecutor`].
///
/// Awaiting resolves with the task's result, or `Err(Canceled)` if the task
/// was aborted. Dropping the handle without detaching cancels the task.
pub type NshJoinHandle<T> = SharedJoinHandle<T, NshAbortTask>;

/// A dynamic NSH region that renders a [`quoin_ui::Node`] tree.
///
/// `f` builds the tree; every NSH signal read while it runs (through a
/// [`NshSignal`], which is what quoin state holds on this backend) is
/// tracked, so the region rebuilds the tree — and only the region — when one
/// of them changes. Node ids become element keys, so NSH keeps the focus,
/// scroll and input state of elements whose id did not change.
///
/// ```ignore
/// #[nsh_core::element::component]
/// fn Panel(_: PanelProps, cx: Scope<NoEvent>) -> impl IntoElement {
///     let quoin = NshContext::new();
///     let count = quoin.create_signal(0_u32);
///     quoin_nsh::panel(move || {
///         quoin_ui::Node::text(format!("Count: {}", count.get()))
///     })
/// }
/// ```
#[cfg(feature = "ui")]
#[must_use]
pub fn panel<F>(f: F) -> nsh_core::element::AnyElement
where
    F: Fn() -> quoin_ui::Node + 'static,
{
    nsh_core::element::dynamic(move || quoin_ui_nsh::render(f()))
}

/// The NSH app root for component `C` (default props): the value
/// `platform::run_app(AppSource::Rust(..), ..)` takes on the desktop hosts.
#[must_use]
pub fn root<C: nsh_core::element::Component>() -> nsh_core::element::Root
where
    C::Props: Default,
{
    nsh_core::element::Root::of::<C>()
}

/// Runs an NSH Rust app whose root is `$root` (`nsh_core::element::Root`) on
/// the given platform crate.
///
/// `run_app` and `AppSource` live in the platform crates (`nsh_platform_macos`,
/// `nsh_platform_linux`, `nsh_platform_windows`, …), not in `nsh-core`, so
/// this macro only lowers to the shape those crates expect:
///
/// ```ignore
/// use nsh_platform_macos as platform;
///
/// fn main() -> impl std::process::Termination {
///     quoin_nsh::run_app!(platform, quoin_nsh::root::<my_app::App>())
/// }
/// ```
///
/// A third argument replaces the platform's default `AppOptions`.
#[macro_export]
macro_rules! run_app {
    ($platform:ident, $root:expr) => {
        $platform::run_app(
            $platform::AppSource::Rust($root),
            $platform::AppOptions::default(),
        )
    };
    ($platform:ident, $root:expr, $options:expr) => {
        $platform::run_app($platform::AppSource::Rust($root), $options)
    };
}

#[cfg(test)]
mod tests {
    use super::{NshContext, NshSignal};
    use nsh_core::element::{Runtime, create_root, effect};
    use quoin_core::{ReactiveContext, Signal};
    use std::{cell::RefCell, rc::Rc};

    fn with_runtime<T>(f: impl FnOnce() -> T) -> T {
        let runtime = Runtime::default();
        let _entered = runtime.enter();
        f()
    }

    #[test]
    fn quoin_signal_writes_rerun_nsh_effects() {
        with_runtime(|| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let (owner, count) = create_root(|| {
                let cx = NshContext::new();
                let count = cx.create_signal(1_i32);
                effect(move || log.borrow_mut().push(count.get()));
                count
            });
            assert_eq!(*seen.borrow(), [1]);
            count.set(2);
            count.update(|n| *n += 1);
            assert_eq!(*seen.borrow(), [1, 2, 3]);
            owner.dispose();
        });
    }

    #[test]
    fn nsh_signal_writes_rerun_an_effect_reading_its_quoin_wrapper() {
        with_runtime(|| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let (owner, raw) = create_root(|| {
                let raw = nsh_core::element::signal_with(
                    "a".to_owned(),
                    nsh_core::element::SignalEquals::Never,
                );
                let wrapped = NshSignal::from_nsh(raw);
                effect(move || log.borrow_mut().push(wrapped.get()));
                raw
            });
            assert_eq!(*seen.borrow(), ["a".to_owned()]);
            raw.set("b".to_owned());
            assert_eq!(*seen.borrow(), ["a".to_owned(), "b".to_owned()]);
            owner.dispose();
        });
    }

    #[cfg(feature = "ui")]
    #[test]
    fn panel_builds_a_dynamic_region_from_a_node_tree() {
        with_runtime(|| {
            let (owner, _element) = create_root(|| super::panel(|| quoin_ui::Node::text("hello")));
            owner.dispose();
        });
    }

    #[test]
    fn globals_share_one_nsh_signal() {
        with_runtime(|| {
            let (owner, ()) = create_root(|| {
                let cx = NshContext::new();
                cx.provide_global(10_i32);
                let a = cx.use_global::<i32>().expect("global was provided");
                let b = cx.use_global::<i32>().expect("global was provided");
                a.set(20);
                assert_eq!(b.get(), 20);
            });
            owner.dispose();
        });
    }
}
