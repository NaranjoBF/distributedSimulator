# Distributed Simulator

## What is this about

This is a learning project, it is meant to teach me distributed systems, rust and low-level systems programming by working on a fun and ambitious project iteratively, the concept is rather simple, to create a distributed "simulation operating system" that allows me to run a simulation of any sort (starting with very basic physics) in multiple parallel processes that own parts of the simulation, e.g. for 2D computer graphics the simulation could be simply splitting the viewport into rectangular sections with one process "owning" the physics of each.

## Roadmap

High-level phases (concrete, implemented behavior lives in [`openspec/specs/`](openspec/specs/)):

1. **Single-node 2D physics & renderer** — Deterministic fixed-point physics (`physics_engine`) and a decoupled 2D observer (`render_cli`): gravity, world boundaries, collisions, and basic playback controls.
2. **Spatial partitioning & observation protocol** — Splitting world space into independently owned regions and streaming read-only state snapshots to observers.
3. **Multi-process distributed runtime** — Running partitioned simulation workers across parallel processes with cross-boundary entity handoff and tick synchronization.

## Repository Layout

- `physics_engine/`, `render_cli/` — Rust workspace crates.
- `openspec/` — Living behavioral specifications (`specs/`) and incremental change proposals (`changes/`).
- `decisions/` — Architecture Decision Records (ADRs) capturing durable architectural bets.
- `journal/` — Personal learning notes and topic-focused brainstorming (`explorations/`); non-normative.

