//! The serde forms.
#![cfg(feature = "serde")]

mod common;

use common::generated;
use serde_json::{from_value, json, to_value};
use zebra_loop_core::Difficulty;
use zebra_loop_generator::{Generated, Params, Terrain};

#[test]
fn terrains() {
    for (terrain, form) in [
        (Terrain::Auto, json!("auto")),
        (Terrain::Open, json!("open")),
        (Terrain::Scattered(4), json!({ "scattered": 4 })),
        (Terrain::Rocks(6), json!({ "rocks": 6 })),
    ] {
        assert_eq!(to_value(terrain).unwrap(), form);
        assert_eq!(from_value::<Terrain>(form).unwrap(), terrain);
    }
}

#[test]
fn parameters_can_be_left_out() {
    let default = Params::default();
    let form = json!({ "terrain": "auto", "max_attempts": 100, "band": null });
    assert_eq!(to_value(&default).unwrap(), form);
    assert_eq!(from_value::<Params>(form).unwrap(), default);
    assert_eq!(from_value::<Params>(json!({})).unwrap(), default);

    let params = Params {
        terrain: Terrain::Rocks(4),
        band: Some(2..=4),
        ..default
    };
    let form = json!({ "terrain": { "rocks": 4 }, "band": { "start": 2, "end": 4 } });
    assert_eq!(from_value::<Params>(form).unwrap(), params);
    assert_eq!(
        from_value::<Params>(to_value(&params).unwrap()).unwrap(),
        params
    );
}

#[test]
fn results() {
    let found = generated(6, 3, Some(Difficulty::Easy), &Params::default());
    let form = to_value(&found).unwrap();
    assert_eq!(
        form,
        json!({
            "puzzle": to_value(&found.puzzle).unwrap(),
            "solution": to_value(&found.solution).unwrap(),
            "difficulty": "easy",
            "exact": true,
            "attempts": 1,
        })
    );
    assert_eq!(from_value::<Generated>(form).unwrap(), found);
}
