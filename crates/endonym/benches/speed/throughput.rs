//! The throughput a benchmark reports, in tags per second.

use criterion::Throughput;

/// A throughput of `count` tags per iteration.
pub(crate) const fn elements(count: usize) -> Throughput {
    Throughput::Elements(count as u64)
}
