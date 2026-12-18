//! Tags and ranges the macros build at compile time. The examples of RFC 5646 Appendix A and of RFC 4647 read as their parse, the macros initialise `const` and `static` items, and a literal the grammar refuses does not compile.

#[cfg(test)]
mod compile_checks;
#[cfg(test)]
mod examples;
