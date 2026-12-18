<!-- Do not open a pull request for a security vulnerability. Report it privately, as SECURITY.md describes. -->

## Summary

<!-- What the change does and why. For language tag behaviour, cite the RFC section that requires it. Link the issue it resolves, for example "Closes #12". A new public item, a new dependency or a breaking change needs an agreed issue first. -->

## Checklist

- [ ] The commit messages follow Conventional Commits, in lowercase, with `!` on a breaking change.
- [ ] Every check in CONTRIBUTING.md passes with no warnings.
- [ ] New behaviour has tests, with the standard's own examples where it gives them.
- [ ] A change to the public API updates every caller, test and doc example in this pull request.
- [ ] `endonym` and `endonym-grammar` still build without `std`, and `endonym-grammar` without `alloc`.
