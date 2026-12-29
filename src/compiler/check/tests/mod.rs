//! What a program's tests say: their claims, what stands in for the real thing, and the places that are counted.

/// Checks tests: what each one claims.
pub mod claims;
/// Checks what stands in for something else in a test: mocks of services and libraries, and functions that are swapped.
pub mod mocks;
/// The places of a program that its tests are counted in: each line of a function, and each way that a line can go.
pub mod places;
/// What a test has in place of the real thing: mocks, swaps, saved results and recordings.
pub mod stands;
