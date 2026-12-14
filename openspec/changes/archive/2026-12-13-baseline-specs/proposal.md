# Proposal

## Why

The project already has working `physics_engine` and `render_cli` crates, but its existing brainstorming documents are too loose and broad to serve as an accurate source of truth. Capturing the implemented behavioral contract in OpenSpec establishes a concrete baseline so future changes (such as collisions, spatial partitioning, and distributed execution) build on verified requirements.

## What Changes

- Document the already-built behavioral contract of `physics_engine` under a new `physics-simulation` capability spec, covering deterministic fixed-point math (`Scalar`/`Vec2D`), `Ball` invariants, `World` state, and fixed-tick (`60 Hz`) semi-implicit Euler stepping under gravity.
- Exclude deprecated experimental stepping methods (`advance_by_delta_secs` and `advance_by_delta_secs_f32`) from the baseline spec so they can be retired cleanly in a future change.
- Document the already-built behavioral contract of `render_cli` under a new `simulation-renderer` capability spec, covering the one-way fixed-point-to-float observer boundary, fixed-timestep accumulator loop with frame-time clamping, and uniform world-to-screen circle projection.
- Exclude incidental demo details (hardcoded 3-ball scene, window title, and specific colors) from normative renderer requirements.
- No application code changes are part of this baseline documentation change.

## Capabilities

### New Capabilities
- `physics-simulation`: Deterministic fixed-point 2D math, ball entity invariants, world state representation, and fixed-tick physics integration under gravity.
- `simulation-renderer`: Real-time 2D visual observer that advances the physics world on a clamped fixed-timestep accumulator and projects fixed-point entities into screen-space circles.

### Modified Capabilities

## Impact

- **Specs**: Introduces `physics-simulation` and `simulation-renderer` as the project's initial durable capability specs once synced/archived.
- **Code**: None (read-only baseline documentation of `physics_engine` and `render_cli`).
- **Dependencies**: None.
