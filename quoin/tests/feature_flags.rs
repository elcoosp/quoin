//! Feature-flag validation — the unit-test half of the Phase 0 rows in
//! `ROADMAP.md`:
//!
//! > M0.1: Add compile-time mutual exclusion for adapter feature flags.
//! > M0.2: Add unit tests for `CancellationToken` and feature flag validation.
//!
//! The mutual exclusion is a `cfg(any(...))` matrix feeding a named
//! `compile_error!` in `quoin/src/lib.rs`; a compile-time failure cannot be
//! exercised by a runtime test, so these tests validate the *real matrix*
//! against the *real manifest* in both directions: every pair of adapter
//! features named by the facade's error message must have exactly one guard
//! row (adding a framework feature without extending the matrix fails
//! here), and every guard row must name two real adapter features
//! (removing one leaves no stale row behind).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

/// The adapter features the facade's compile error names — the canonical,
/// user-facing list (`Choose exactly one: ...`).
fn adapter_features_from_message(lib_rs: &str) -> BTreeSet<String> {
    let marker = "Only one framework adapter feature";
    let at = lib_rs.find(marker).unwrap_or_else(|| {
        panic!("the mutual-exclusion compile_error! message is missing from quoin/src/lib.rs")
    });
    // Bound the extraction to the compile_error literal itself (it ends at
    // the first `\n);`): the rest of lib.rs is documentation full of
    // backticked identifiers that must not leak into the feature set.
    let rest = &lib_rs[at..];
    let literal = &rest[..rest.find("\n);").unwrap_or(rest.len())];
    literal
        .split('`')
        .skip(1)
        .step_by(2)
        // Source-text tokens between backticks; skip prose fragments, the
        // line-continuation tail and the literal terminator.
        .filter(|token| !token.is_empty() && !token.contains([' ', '\n', '\r', '\\', '"']))
        .map(str::to_owned)
        .collect()
}

/// Feature names from the facade's `[features]` section.
fn declared_features(cargo_toml: &str) -> BTreeSet<String> {
    let mut features = BTreeSet::new();
    let mut in_features = false;
    for line in cargo_toml.lines() {
        if line.starts_with('[') {
            in_features = line.trim() == "[features]";
            continue;
        }
        if in_features && let Some((name, _)) = line.split_once('=') {
            let name = name.trim();
            if !name.is_empty() && !name.starts_with('#') {
                features.insert(name.to_owned());
            }
        }
    }
    features
}

/// Guard rows `all(feature = "a", feature = "b")` from the `cfg(any(...))`
/// block that sits directly above the mutual-exclusion `compile_error!`.
fn exclusion_pairs(lib_rs: &str) -> BTreeSet<(String, String)> {
    let error_at = lib_rs
        .find("Only one framework adapter feature")
        .expect("mutual-exclusion compile_error! not found in quoin/src/lib.rs");
    let cfg_at = lib_rs[..error_at]
        .rfind("#[cfg(any(")
        .expect("the mutual-exclusion #[cfg(any(...))] block was not found above it");
    let block = &lib_rs[cfg_at..error_at];
    block
        .lines()
        .filter(|line| line.contains("all(feature = \""))
        .map(|line| {
            let quoted: Vec<&str> = line.split('"').collect();
            let (a, b) = (
                quoted.get(1).copied().unwrap_or_default(),
                quoted.get(3).copied().unwrap_or_default(),
            );
            assert!(
                !a.is_empty() && !b.is_empty(),
                "malformed guard row in the mutual-exclusion matrix: {line:?}"
            );
            if a < b {
                (a.to_owned(), b.to_owned())
            } else {
                (b.to_owned(), a.to_owned())
            }
        })
        .collect()
}

/// Every adapter feature the facade promises in its compile error must be a
/// declared cargo feature — a renamed flag without a manifest entry would
/// make the error impossible to satisfy.
#[test]
fn every_named_adapter_feature_is_declared_in_the_manifest() {
    let cargo_toml = read("Cargo.toml");
    let declared = declared_features(&cargo_toml);
    let named = adapter_features_from_message(&read("src/lib.rs"));
    assert!(
        !named.is_empty(),
        "the compile_error! message names no adapter features"
    );
    let undeclared: Vec<&String> = named.iter().filter(|f| !declared.contains(*f)).collect();
    assert!(
        undeclared.is_empty(),
        "adapter features named by the compile error but missing from [features]: {undeclared:?}"
    );
}

/// The `cfg(any(...))` guard matrix must contain exactly one row for every
/// unordered pair of adapter features — no missing pair (a combination that
/// compiles instead of erroring) and no stale pair (a row naming a removed
/// feature, dead code by construction).
#[test]
fn mutual_exclusion_matrix_covers_exactly_all_feature_pairs() {
    let lib_rs = read("src/lib.rs");
    let named: Vec<String> = adapter_features_from_message(&lib_rs).into_iter().collect();
    let actual = exclusion_pairs(&lib_rs);

    let mut expected = BTreeSet::new();
    for (i, a) in named.iter().enumerate() {
        for b in &named[i + 1..] {
            expected.insert(if a < b {
                (a.clone(), b.clone())
            } else {
                (b.clone(), a.clone())
            });
        }
    }

    let missing: Vec<_> = expected.difference(&actual).collect();
    let stale: Vec<_> = actual.difference(&expected).collect();
    assert!(
        missing.is_empty(),
        "feature pairs with no mutual-exclusion guard row (they would compile silently): {missing:?}"
    );
    assert!(
        stale.is_empty(),
        "guard rows naming removed adapter features (dead rows): {stale:?}"
    );
}
