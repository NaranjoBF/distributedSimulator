# Agent Guidelines

## Knowledge Boundaries

- `openspec/specs/` — Authoritative behavioral specifications for the current system.
- `openspec/changes/` — Incremental work proposals (active and archived).
- `decisions/` — Durable Architecture Decision Records (ADRs) to respect when designing or modifying the system.
- `journal/` — Personal learning notes and exploratory brainstorming. Treat everything in `journal/` as **non-normative** unless the user explicitly points to a file as context.

## Working with ADRs (`decisions/`)

- **Configuration**: `adr.config.json` defines `adrDir` (`decisions`), `idFormat` (`date-sequence` -> `YYYYMMDD-NN-<slug>.md` with frontmatter `id: ADR-YYYYMMDD-NN`), and allowed `topics` / `concerns`.
- **Authoring**:
  - Follow `decisions/TEMPLATE.md` for frontmatter and structure (body H1 must match `<id>: <title>`).
  - Declare any referenced ADR IDs in frontmatter relationship fields (`related_to`, `depends_on`, `supersedes`, `superseded_by`, `refines`, `conflicts_with`).
  - Do not link ADRs to non-normative `journal/` notes.
  - Add new ADRs to the matching topic section in `decisions/README.md`.
- **Tooling (`@kompiro/adr-tools`)**:
  - This repo does not have a local `node_modules`; invoke the CLI via `npx -y @kompiro/adr-tools <subcommand>`.
  - Always run validation after creating or editing ADRs:
    - `npx -y @kompiro/adr-tools validate` — schema, ID/title, and cross-reference checks.
    - `npx -y @kompiro/adr-tools check-assumptions` — verify `assumptions` entries (`file:`, `symbol:`, `grep:`) if present.
    - `npx -y @kompiro/adr-tools check-permalinks` — verify `permalinks` entries if present.
  - Other read-only query subcommands: `extract`, `search`, `refs`, `visualize`.
  - Only run `npx -y @kompiro/adr-tools regenerate` (which generates `effective.md` and `graph*` files) when explicitly requested.
