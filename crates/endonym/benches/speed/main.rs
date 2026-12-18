//! The speed of `endonym`, with `langtag` 1.1.0, `oxilangtag` 0.1.6 and `language-tags` 0.3.2 run on the same inputs as a reference wherever they offer the same operation.
//!
//! Before the measurements it prints how many tags of each input every crate accepts, since a crate that refuses a tag does less work on it.

mod acceptance;
mod accessors;
mod canonical_form;
mod extension_tags;
mod lookup;
mod lookup_lists;
mod parsing;
mod registry_corpus;
mod rfc_examples;
mod storage;
mod throughput;

use criterion::Criterion;

/// Prints the acceptance counts, then runs every benchmark group that the command line selects.
fn main() {
    acceptance::report();
    let mut criterion = Criterion::default().configure_from_args();
    parsing::bench(&mut criterion);
    accessors::bench(&mut criterion);
    storage::bench(&mut criterion);
    canonical_form::bench(&mut criterion);
    lookup::bench(&mut criterion);
    criterion.final_summary();
}
