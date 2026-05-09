# semisafe

[![docs.rs](https://img.shields.io/docsrs/semisafe)](https://docs.rs/semisafe/latest/semisafe/)
[![Crates.io Version](https://img.shields.io/crates/v/semisafe)](https://crates.io/crates/semisafe)
![Crates.io License](https://img.shields.io/crates/l/semisafe)

`semisafe` is a crate containing semi-safe utilities for performance-critical Rust code. Every function in this crate is safe in debug mode and unsafe in release mode. This is meant to provide an improved alternative to strictly-unsafe methods like `get_unchecked`.

- Only use these methods in places where the code should NEVER panic. Treat them as unchecked methods.
- You should have comprehensive automated tests around code when using these functions. Run them in debug mode to catch unexpected behavior. Distribute in release mode to get the performance benefits.

Disclaimer: YOU PROBABLY DON'T NEED THIS CRATE. IF YOU AREN'T SURE WHETHER YOU NEED THIS CRATE, THEN YOU DON'T NEED THIS CRATE. This crate is intended for low-level, performance-critical code. You do not need it for everyday applications.
