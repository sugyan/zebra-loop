//! Reading techniques from the command line.

use zebra_loop_solver::logic::{LADDER, Technique};

/// A technique by its id. Capital letters, `_` for `-` and a missing `-` do not
/// matter, so that `WhatIf` is found as well.
pub fn technique(name: &str) -> Result<Technique, String> {
    let key = |name: &str| {
        let letters = name.trim().chars().filter(|c| !matches!(c, '-' | '_'));
        letters.collect::<String>().to_ascii_lowercase()
    };
    LADDER
        .iter()
        .find(|rung| key(rung.id) == key(name))
        .map(|rung| rung.technique)
        .ok_or_else(|| {
            let ids = LADDER.map(|rung| rung.id).join(", ");
            format!("not a technique; there are {ids}")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn techniques_are_read_by_their_ids() {
        for rung in LADDER {
            assert_eq!(technique(rung.id), Ok(rung.technique));
        }
        assert_eq!(technique("WhatIf"), Ok(Technique::WhatIf));
        assert_eq!(technique(" deep_what_if"), Ok(Technique::DeepWhatIf));
        assert!(technique("what").is_err());
        assert!(technique("").is_err());
    }
}
