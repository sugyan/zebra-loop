//! Reading terrains and techniques from the command line.

use zebra_loop_generator::Terrain;
use zebra_loop_solver::logic::{LADDER, Technique};

/// `auto`, `open`, `scattered-4` or `rocks-6`, as `Terrain` prints them.
pub fn terrain(name: &str) -> Result<Terrain, String> {
    let amount = |k: &str| {
        k.parse()
            .map_err(|_| format!("`{k}` is not a number of black cells"))
    };
    match name.split_once('-') {
        None if name == "auto" => Ok(Terrain::Auto),
        None if name == "open" => Ok(Terrain::Open),
        Some(("scattered", k)) => amount(k).map(Terrain::Scattered),
        Some(("rocks", k)) => amount(k).map(Terrain::Rocks),
        _ => Err("expected auto, open, scattered-K or rocks-K".to_string()),
    }
}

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
    fn terrains_are_read_as_they_are_printed() {
        for wanted in [
            Terrain::Auto,
            Terrain::Open,
            Terrain::Scattered(4),
            Terrain::Rocks(12),
        ] {
            assert_eq!(terrain(&wanted.to_string()), Ok(wanted));
        }
        for name in [
            "", "Open", "rocks", "rocks-", "rocks-x", "open-3", "lakes-3",
        ] {
            assert!(terrain(name).is_err(), "{name}");
        }
    }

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
