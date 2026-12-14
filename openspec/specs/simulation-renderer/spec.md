# simulation-renderer Specification

## Purpose

Provides a real-time 2D visual observer that drives discrete simulation ticks independently of display frame rate and projects physical-unit world entities onto screen space without affecting simulation determinism.

## Requirements

### Requirement: One-way read-only observation boundary
The renderer SHALL act as a read-only observer during rendering, isolating display and floating-point conversion to the render boundary so rendering never mutates or introduces non-determinism into simulation state.

#### Scenario: Rendering preserves deterministic world state
- **GIVEN** a physics world containing balls in fixed-point physical units
- **WHEN** a frame is rendered
- **THEN** the renderer MUST read entity positions and radii without mutating simulation state
- **AND** any conversion to floating-point display coordinates MUST remain strictly local to rendering

### Requirement: Frame-rate-independent simulation pacing
The renderer SHALL decouple simulation progression from display refresh rate so that simulated time advances at real-time pace (`60` fixed ticks per wall-clock second) regardless of how fast or slow frames render, without dropping sub-tick elapsed time between frames.

#### Scenario: Variable display frame rate preserves real-time pace
- **GIVEN** a running simulation under normal frame durations
- **WHEN** frames render faster or slower than `60 Hz`
- **THEN** the renderer MUST advance the world by discrete fixed ticks at a rate matching `60` ticks per elapsed wall-clock second
- **AND** sub-tick elapsed time remaining after a frame MUST carry over into subsequent frames

### Requirement: Bounded catch-up under host stalls
The renderer SHALL cap the elapsed wall time processed for any single frame so that severe host stalls cause graceful simulation slowdown rather than unbounded catch-up ticks or runaway latency.

#### Scenario: Severe frame stall triggers graceful slowdown
- **WHEN** a single frame's elapsed wall time exceeds the maximum per-frame catch-up cap
- **THEN** the renderer MUST process at most the capped duration's worth of fixed ticks for that frame
- **AND** excess elapsed time beyond the cap MUST be discarded rather than queued indefinitely

### Requirement: Uniform physical-to-screen circle projection
The renderer SHALL clear the frame before drawing and SHALL render every ball in the world as a 2D circle whose screen position and radius are mapped from physical meters to screen pixels using a single uniform scale factor.

#### Scenario: World entities are projected uniformly onto the display
- **GIVEN** a world containing balls with positions `(x_m, y_m)` and radii `r_m` in physical meters and a fixed uniform scale factor `S` (pixels per meter)
- **WHEN** a frame is rendered
- **THEN** the renderer MUST clear the frame background
- **AND** it MUST draw a circle for every ball centered at `(x_m * S, y_m * S)` with radius `r_m * S` pixels
