# Domain Docs

How engineering skills consume `grid-wm`'s domain documentation when exploring the codebase.

## Before exploring, read these

- **`GLOSSARY.md`** at the repo root.
- **`docs/adr/`**: read ADRs touching the area you are about to work in.

If an ADR does not exist yet for an area, proceed silently. Create ADRs and new glossary entries lazily via `domain-modeling` when terms or architectural decisions actually settle.

## File structure

```text
/
├── GLOSSARY.md
├── docs/adr/
│   ├── README.md
│   └── 0001-<decision>.md
├── crates/
└── apps/
```

## Use the glossary's vocabulary

Name domain concepts in issue titles, code, tests, and PRs using the exact terms defined in `GLOSSARY.md`. If a needed concept is missing, record it via `domain-modeling` rather than inventing ad-hoc synonyms.

## Flag ADR conflicts

If a proposal contradicts an existing ADR, surface it explicitly rather than silently overriding:

> _Contradicts ADR-0001 (<title>), worth reopening because…_
