//! File Docstring
//!
//! Provides a description ...
//! there are possible to make :
//! - bullet1
//! - [`bullet2`]
//!
//! [`bullet2`]: http://thatwaseasy.example.com

/// Brief.
///
/// Description.
///
/// * `foo` - Text about foo.
/// * `bar` - Text about bar.

pub fn some_function(arg: u8) -> u8 {
    arg + 1
}

/// A small structure
#[allow(unused)]
struct Organization {
    /// Organization's value
    attr1: u8,
    /// Organization's name
    attr2: String,
}

#[allow(unused)]
fn main() {}
