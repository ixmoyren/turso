//! Generate human-readable names for tests and fuzzers.
//!
//! The adjective and name lists are copied from the CC0-licensed
//! `anarchist-readable-name-generator-lib` crate. See `NOTICE.md`.

mod names;

use names::{ADJECTIVES, NAMES};
use rand::RngExt;
use rand::seq::IndexedRandom;

/// Generate a readable name with a custom separator.
///
/// Picks one adjective and one name uniformly at random and joins them with
/// `separator`.
pub fn readable_name_custom<R: RngExt + ?Sized>(separator: &str, rng: &mut R) -> String {
    format!(
        "{}{}{}",
        ADJECTIVES
            .choose(rng)
            .expect("the adjective list is not empty"),
        separator,
        NAMES.choose(rng).expect("the name list is not empty")
    )
}

/// Generate a readable name using the default underscore separator.
pub fn readable_name() -> String {
    let mut rng = rand::rng();
    readable_name_custom("_", &mut rng)
}
