# Design

## Context

This design covers the initial single-process foundation of the simulator (`physics_engine` and `render_cli`) as of 2026-12-13. See [proposal.md](proposal.md) for change scope and the capability specs (`specs/physics-simulation/spec.md`, `specs/simulation-renderer/spec.md`) for the behavioral contracts.

The project's long-term architecture is a distributed simulation runtime where headless worker processes own spatial partitions of a deterministic world and one or more renderers observe snapshots. The initial single-process foundation is structured so its crate boundaries and numeric representation already respect that split.

## Goals / Non-Goals

**Goals:**
- Provide deterministic, cross-platform bit-identical 2D ball physics in standard physical units (meters, seconds, kilograms) advancing in discrete `60 Hz` ticks.
- Decouple simulation progression from display refresh rate and bound catch-up work during host stalls.
- Isolate floating-point conversion and graphics concerns behind a one-way read-only render boundary so the simulation core stays headless-ready.

**Non-Goals:**
- Collisions, world boundaries, or forces beyond constant downward gravity.
- Distributed execution, spatial partitioning, state synchronization, or networking.
- Interactive renderer controls (play/pause/reset, CLI configuration) or render-state interpolation.

## Decisions

### 1. Fixed-point representation: `fixed::types::I32F32`
- **Choice**: `Scalar` is aliased to signed 64-bit fixed-point `I32F32` (32 integer bits, 32 fractional bits) from the `fixed` crate; `Vec2D` stores `{ x: Scalar, y: Scalar }`.
- **Rationale**: Guarantees cross-platform bit-identical arithmetic for future multi-node synchronization without FPU rounding drift (see `docs/adr/20260926-01-use-fixed-point-arithmetic.md`). `I32F32` gives generous dynamic range (~±2.1×10^9 m) and sub-nanometer precision (~2.3×10^-10 m) in a single 64-bit integer word.
- **Alternatives considered**: Hardware `f32`/`f64` (non-deterministic across targets/compilers); software IEEE-754 emulation (higher complexity and overhead than needed for this foundation).

### 2. Integration method: Semi-implicit Euler at fixed 60 Hz
- **Choice**: `World::advance_one_tick` updates `velocity += TICK_SECS * GRAVITY` then `position += TICK_SECS * velocity`, with `TICK_HZ = 60`, `TICK_SECS = (1 << 32) / 60`, and `GRAVITY = (0, 9.8)` (positive-Y downward to align with 2D screen coordinates).
- **Rationale**: Simple and inexpensive per tick compared to closed-form analytical trajectories, and directly extensible once discrete collision detection and force impulses are introduced.
- **Alternatives considered**: Analytical trajectory equations `y = y0 + v0*t + 0.5*g*t^2` (breaks down as soon as collisions/impulses interrupt motion); explicit Euler (less stable energetically).

### 3. Rendering framework & unit boundary: `macroquad` with `f32` projection at 20 px/m
- **Choice**: `render_cli` uses `macroquad` and converts fixed-point `Scalar` fields to `f32` only inside `render(&world)`, scaling meters to pixels by `PIXELS_PER_METER = 20.0` (see `docs/adr/20261019-01-use-macroquad-for-rendering.md`).
- **Rationale**: Keeps rendering concerns out of the simulation core so worker processes can remain headless and deterministic, and avoids investing in low-level windowing/rasterization before tackling distributed systems.
- **Alternatives considered**: Fixed-point or rational numerator/denominator scaling inside a custom framebuffer (`winit` + `softbuffer`/`pixels`); full ECS engine (`bevy`); immediate-mode GUI (`egui`).

### 4. Simulation pacing mechanism: "Fix your timestep" accumulator
- **Choice**: The main loop measures per-frame wall time via `get_frame_time().min(0.25)`, accumulates it in `acc: f32`, and loops `while acc >= World::TICK_SECS_F32 { acc -= World::TICK_SECS_F32; world.advance_one_tick(); }` before calling `render(&world)`.
- **Rationale**: Decouples simulation speed from display FPS and prevents the "spiral of death" on slow hosts by capping each frame's catch-up window to `0.25 s` (at most 15 ticks per frame).
- **Alternatives considered**: Variable `dt` passed directly into physics (breaks determinism and worsens tunneling on lag spikes); lockstep one-tick-per-frame (ties simulation speed to display refresh rate).

## Risks / Trade-offs

- **Fixed-point overflow on extreme coordinates or velocities** → `I32F32` arithmetic can overflow if values exceed ±2^31; acceptable for the current scope, will need bounds/checked math when larger worlds or high-energy collisions are added.
- **No render-state interpolation** → Rendering displays the latest discrete tick state rather than interpolating `prev_state` and `curr_state` by `acc / TICK_SECS_F32`, which can cause slight visual micro-stutter at non-60 Hz refresh rates; easy to add later inside `render_cli` without touching `physics_engine`.
- **Legacy experimental stepping methods in `physics_engine`** → `advance_by_delta_secs` and `advance_by_delta_secs_f32` still exist in `physics_engine/src/lib.rs` (and `integ_tests.rs`) but are excluded from `physics-simulation` so a follow-up cleanup change can remove them without spec churn.
- **Unused private `Ball::mass` field and hardcoded demo scene** → `Ball` validates and stores `mass` privately without using it yet (ready for future momentum/collisions), and `render_cli/src/main.rs` hardcodes a 3-ball `"Ballero"` scene as temporary demo scaffolding.
