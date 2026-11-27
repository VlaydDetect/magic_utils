# enum-equality Specification

## Purpose

Defines equality for enum values and the single-field payload comparisons provided by the local `EnumPartialEq` derive.

## Requirements

### Requirement: Compare enum values by variant and payload

Generated enum equality SHALL return false for different variants and use the payload's `PartialEq` for two values of the same variant.

#### Scenario: Compare distinct variants

- **WHEN** the consumer compares two values of different supported variants of the same enum
- **THEN** the values compare unequal in both directions without panicking.

#### Scenario: Compare the same variant

- **WHEN** the consumer compares two values of the same variant
- **THEN** the equality result equals the comparison result for their payloads.

### Requirement: Compare a variant with its payload type

The derive SHALL preserve enum-to-payload and payload-to-enum comparison for supported single-field tuple variants with distinct payload types.

#### Scenario: Compare a payload with both matching and different variants

- **WHEN** the consumer compares a payload value with a matching variant or a different variant
- **THEN** the matching variant compares its payload and the different variant compares unequal in either operand order.

### Requirement: Diagnose unsupported variant shapes

The derive SHALL reject unsupported variant shapes and duplicate payload types with a compile-time error tied to the relevant variant or payload.

#### Scenario: Unsupported shape

- **WHEN** the derive encounters a unit, struct, or multi-field tuple variant
- **THEN** it points to that variant with a diagnostic describing the supported single-field tuple shape.
