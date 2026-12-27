use super::*;

use crate::common_syntax::internal_prelude::*;

use crate::octomi::*;

use insta::assert_debug_snapshot;

#[test]
fn comments_example_survives_round_trip() {
    let out = check_round_trip("comments.octo", include_str!("../examples/comments.octo"));
    assert_debug_snapshot!(out);
}

#[test]
fn tour_example_survives_round_trip() {
    let out = check_round_trip("tour.octo", include_str!("../examples/tour.octo"));
    assert_debug_snapshot!(out);
}

#[test]
fn thunky_nat_example_survives_round_trip() {
    let out = check_round_trip("thunkyNat.octo", include_str!("../examples/thunkyNat.octo"));
    assert_debug_snapshot!(out);
}

#[test]
fn well_founded_division_example_survives_round_trip() {
    let out = check_round_trip(
        "wellFoundedDivision.octo",
        include_str!("../examples/wellFoundedDivision.octo"),
    );
    assert_debug_snapshot!(out);
}

fn check_round_trip(file_short_name: &str, file_content: &str) -> Vec<u8> {
    let file_id = FileId::from_str(file_short_name);
    let tokens = file_content.lex(file_id).unwrap();
    let parsed = cst::Term::parse(tokens).unwrap();
    let original_term = (&parsed)
        .with_context(ContextRefs::EMPTY)
        .octomi_to_misa(&mut Env::default())
        .unwrap_or_else(|e| {
            let e = e.with_default_fmt_params();
            panic!("{e:#?}")
        })
        .0
        .without_source_map;
    let compressed_term = KozoTerm::from_term(&original_term);
    let decompressed_term = compressed_term.to_term(&mut Env::default());

    if original_term.digest() != decompressed_term.digest() {
        panic!("original_term != decompressed_term")
    }

    compressed_term.into_bytes()
}
