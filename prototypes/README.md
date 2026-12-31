# Prototypes

Quarantined throwaway experiments (excluded from the production Cargo workspace).

- Production crates in `crates/` and `apps/` must never depend on `prototypes/`.
- Once an experiment answers its design question, rewrite the validated design clean-room in `crates/` or `apps/` and delete the prototype.
