// Bench/property tests use fixed and hostile inputs directly; unwrap/expect,
// slicing, and panicking asserts are the test signal here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

//! Dataset-scale pattern (ROADMAP 27Q2-S1): registries are generated in
//! setup at realistic sizes — 1/5/20 checks for a single service, 100 and
//! 1000 checks for fleet-scale aggregators — and built OUTSIDE the timed
//! section, so only the probe itself is measured. (`registry_new` and
//! `add_check` intentionally measure construction; that is their subject.)
//!
//! Historical note: the check_all benches used to build the registry
//! inside `b.iter(|| async { .. })`, which both timed construction and
//! never polled the returned future — they measured registration, not
//! probing. The scale-tier redesign polls the probe for real.

use criterion::{Criterion, criterion_group, criterion_main};
use healthkit::{HealthCheckError, HealthRegistry, HealthStatus};

/// Registry sizes for the `check_all` group: single-service registries
/// (1/5/20) plus fleet-scale aggregators (100/1000 checks).
const CHECK_COUNTS: &[usize] = &[1, 5, 20, 100, 1000];

/// Size of the mixed-status failure registry: 900 healthy, 50 degraded,
/// 50 failing — the realistic shape of a large fleet aggregator where a
/// minority of dependencies are unhappy.
const FAIL_REGISTRY_SIZE: usize = 1000;

fn bench_registry_new(c: &mut Criterion) {
    c.bench_function("registry_new", |b| {
        b.iter(|| {
            let registry = HealthRegistry::new();
            std::hint::black_box(registry);
        });
    });
}

fn bench_add_check(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    c.bench_function("add_check", |b| {
        b.iter(|| {
            let registry = HealthRegistry::new();
            registry.add_check("check", || async { Ok(HealthStatus::Healthy) });
            std::hint::black_box(registry);
        });
    });
    drop(rt);
}

fn run_check_all(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut group = c.benchmark_group("check_all");

    for &num_checks in CHECK_COUNTS {
        // Registry construction is setup: only check_all is timed.
        let registry = HealthRegistry::new();
        for i in 0..num_checks {
            registry.add_check(format!("check_{i}"), || async { Ok(HealthStatus::Healthy) });
        }
        // criterion 0.5 gates `to_async` behind its `async` feature, so
        // the probe is driven via block_on (criterion stays dep-untouched).
        group.bench_function(format!("{num_checks} checks"), |b| {
            b.iter(|| {
                let results = rt.block_on(registry.check_all());
                std::hint::black_box(results);
            });
        });
    }

    group.finish();
}

fn run_check_all_with_failures(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    // Mixed-status registry built in setup; i % 20 == 0 failing (50),
    // i % 20 == 10 degraded (50), rest healthy (900).
    let registry = HealthRegistry::new();
    for i in 0..FAIL_REGISTRY_SIZE {
        match i % 20 {
            0 => registry.add_check(format!("failing_{i}"), || async {
                Err(HealthCheckError::CheckFailed("oops".into()))
            }),
            10 => registry.add_check(format!("degraded_{i}"), || async {
                Ok(HealthStatus::Degraded)
            }),
            _ => registry.add_check(format!("ok_{i}"), || async { Ok(HealthStatus::Healthy) }),
        }
    }

    c.bench_function("check_all_with_failures_1000", |b| {
        b.iter(|| {
            let results = rt.block_on(registry.check_all());
            std::hint::black_box(results);
        });
    });
}

criterion_group!(
    benches,
    bench_registry_new,
    bench_add_check,
    run_check_all,
    run_check_all_with_failures,
);
criterion_main!(benches);
