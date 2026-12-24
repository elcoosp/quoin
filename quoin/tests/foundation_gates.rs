//! Contract gate for the `M0.2: Testing Infrastructure` row of
//! `ROADMAP.md` (Phase 0: Foundation):
//!
//! > Set up GitHub Actions CI for Linux, macOS, Windows, and WASM targets.
//! > Add unit tests for `CancellationToken` and feature flag validation.
//! > Integrate `cargo audit`, `cargo deny`, and `rustfmt`/`clippy` checks.
//!
//! The row's deliverable is the CI surface itself, so these tests pin the
//! committed workflow rather than a mirror of it: the OS matrix, the WASM
//! target gate, and the supply-chain tools must stay wired in
//! `.github/workflows/ci.yml` — the same both-directions contract style the
//! workspace uses for `docs/BACKEND-PARITY.md` and the emitter matrix.

use std::fs;
use std::path::Path;

fn ci_workflow() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/ci.yml");
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

/// Linux is the primary gate, but the framework-free core suite must also
/// run on macOS and Windows so platform-specific core regressions fail CI
/// instead of surfacing downstream in an adapter port.
#[test]
fn ci_runs_the_core_suite_on_linux_macos_and_windows() {
    let ci = ci_workflow();
    for (runner, os) in [
        ("ubuntu-latest", "Linux"),
        ("macos-latest", "macOS"),
        ("windows-latest", "Windows"),
    ] {
        assert!(
            ci.contains(&format!("runs-on: {runner}")),
            "M0.2 requires CI on {os}: no job with `runs-on: {runner}` in ci.yml"
        );
    }
}

/// The WASM target is a first-class M0.2 deliverable, not a future-horizons
/// item: the workflow must install `wasm32-unknown-unknown` and gate the
/// framework-free crates against it (quoin-core compiles for wasm — see the
/// `keys` runtime's browser listener path).
#[test]
fn ci_checks_the_wasm_target() {
    let ci = ci_workflow();
    assert!(
        ci.contains("wasm32-unknown-unknown"),
        "M0.2 requires a WASM target gate: `wasm32-unknown-unknown` never appears in ci.yml"
    );
}

/// Supply-chain and hygiene integration: `cargo deny check` and
/// `cargo audit` must run in CI next to the rustfmt/clippy gates (the
/// security half of the M0.2 noun).
#[test]
fn ci_integrates_cargo_audit_and_cargo_deny() {
    let ci = ci_workflow();
    assert!(
        ci.contains("cargo deny check"),
        "M0.2 requires cargo-deny integration: no `cargo deny check` step in ci.yml"
    );
    assert!(
        ci.contains("cargo audit"),
        "M0.2 requires cargo-audit integration: no `cargo audit` step in ci.yml"
    );
    assert!(
        ci.contains("cargo fmt --all --check"),
        "M0.2 requires the rustfmt gate: no `cargo fmt --all --check` step in ci.yml"
    );
    assert!(
        ci.contains("cargo clippy"),
        "M0.2 requires the clippy gate: no `cargo clippy` step in ci.yml"
    );
}
