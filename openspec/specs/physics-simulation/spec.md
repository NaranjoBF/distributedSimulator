# physics-simulation Specification

## Purpose

Provides deterministic 2D fixed-point physics simulation in standard physical units (meters, seconds, kilograms) for rigid circular bodies evolving in discrete fixed-rate ticks under constant gravity.

## Requirements

### Requirement: Deterministic fixed-point numeric representation
The physics engine SHALL represent physical scalar quantities (meters, seconds, kilograms) and 2D vector components using deterministic fixed-point arithmetic rather than hardware floating-point types so simulation results remain bit-identical across platforms and architectures.

#### Scenario: Exact equality of fixed-point values
- **WHEN** two 2D vectors are constructed from identical integer or fixed-point component values
- **THEN** they MUST compare as exactly equal

### Requirement: 2D vector arithmetic
The physics engine SHALL support 2D vector addition, vector subtraction, in-place vector addition, commutative scalar multiplication, and in-place scalar multiplication.

#### Scenario: Vector addition and subtraction
- **WHEN** two 2D vectors `(x1, y1)` and `(x2, y2)` are added or subtracted
- **THEN** the result MUST be `(x1 + x2, y1 + y2)` for addition and `(x1 - x2, y1 - y2)` for subtraction

#### Scenario: In-place vector addition
- **WHEN** a vector `(x2, y2)` is added in place to a mutable vector `(x1, y1)`
- **THEN** the mutable vector MUST become `(x1 + x2, y1 + y2)`

#### Scenario: Commutative scalar multiplication and in-place scaling
- **WHEN** a 2D vector `(x, y)` is multiplied by a scalar `s` on either side, or scaled in place by `s`
- **THEN** the result MUST be `(x * s, y * s)`

### Requirement: Ball entity invariants
The physics engine SHALL model each ball with a 2D position (meters), 2D velocity (meters per second), radius (meters), and mass (kilograms), and SHALL reject construction of any ball with a negative radius or negative mass.

#### Scenario: Valid ball construction
- **WHEN** a ball is constructed with non-negative radius and non-negative mass
- **THEN** construction MUST succeed and preserve the provided position, velocity, radius, and mass

#### Scenario: Negative radius rejected
- **WHEN** a ball is constructed with a radius strictly less than zero
- **THEN** construction MUST fail with a negative-radius error

#### Scenario: Negative mass rejected
- **WHEN** a ball is constructed with a mass strictly less than zero
- **THEN** construction MUST fail with a negative-mass error

#### Scenario: Position and velocity mutation
- **WHEN** a caller updates a ball's position or velocity components
- **THEN** the ball MUST retain the updated values

### Requirement: World state and simulation constants
The physics engine SHALL maintain a world containing a collection of balls operating at a fixed discrete rate of `60 Hz` (`1/60 s` per tick) under constant downward gravitational acceleration of `(0, 9.8)` meters per second squared.

#### Scenario: World initialization with balls
- **WHEN** a world is initialized with a collection of balls
- **THEN** the world MUST preserve all provided balls in their initial states

### Requirement: Single-tick semi-implicit Euler progression
The physics engine SHALL advance a world from tick `n` to tick `n + 1` by applying constant gravity to every ball's velocity over one fixed tick (`1/60 s`) and then advancing each ball's position using its newly updated velocity.

#### Scenario: Single fixed tick advances all balls
- **GIVEN** a world containing one or more balls with positions `p_i` and velocities `v_i` at tick `n`
- **WHEN** the world advances by one fixed tick (`dt = 1/60 s`)
- **THEN** every ball's velocity at tick `n + 1` MUST be `v_i' = v_i + dt * gravity`
- **AND** every ball's position at tick `n + 1` MUST be `p_i' = p_i + dt * v_i'`
