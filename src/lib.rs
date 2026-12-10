//! `semisafe` is a crate containing semi-safe utilities for performance-critical Rust code.
//! Every function in this crate is safe in debug mode and unsafe in release mode.
//! This is meant to provide an improved alternative to strictly-unsafe methods like `get_unchecked`.
//!
//! - Only use these methods in places where the code should NEVER panic.
//!   Treat them as unchecked methods.
//! - You should have comprehensive automated tests around code when using these functions.
//!   Run them in debug mode to catch unexpected behavior.
//!   Distribute in release mode to get the performance benefits.
//!
//! Disclaimer: YOU PROBABLY DON'T NEED THIS CRATE.
//! IF YOU AREN'T SURE WHETHER YOU NEED THIS CRATE,
//! THEN YOU DON'T NEED THIS CRATE.
//! This crate is intended for low-level, performance-critical code.
//! You do not need it for everyday applications.

pub mod cmp;
pub mod nonzero;
pub mod option;
pub mod result;
pub mod slice;

/// Indicates code that should never be reached.
///
/// Panics with a message if reached in debug mode,
/// causes undefined behavior via `unreachable_unchecked`
/// in release mode.
///
/// # Panics
///
/// Panics in debug builds when called.
pub fn unreachable(message: &str) -> ! {
    #[cfg(debug_assertions)]
    {
        unreachable!("{}", message);
    }

    #[cfg(not(debug_assertions))]
    {
        let _ = message;
        unsafe {
            use std::hint::unreachable_unchecked;
            unreachable_unchecked()
        }
    }
}

// Calling `unreachable` without debug assertions is undefined behavior.
#[cfg(all(test, debug_assertions))]
mod tests {
    use super::unreachable;

    #[test]
    #[should_panic(expected = "unexpected state")]
    fn unreachable_panics_with_supplied_message() {
        unreachable("unexpected state");
    }

    #[test]
    fn unreachable_emits_never_type() {
        let _value = if true {
            100
        } else {
            unreachable("");
        };
        // Compilation test--no asserts required
    }
}
