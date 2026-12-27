use crate::common_syntax::internal_prelude::*;

use crate::octomi::*;

use insta::assert_debug_snapshot;

struct PrettyPrinted<T>(T);

impl Debug for PrettyPrinted<(SourceMappedTerm, NormalizedType)> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (term, type_) = &self.0;

        f.debug_struct("TransformedTermAndType")
            .field(
                "term",
                &(&term.without_source_map)
                    .with_non_printed_context(DebNameContextRef::EMPTY)
                    .with_default_fmt_params(),
            )
            .field(
                "type_",
                &type_
                    .with_non_printed_context(DebNameContextRef::EMPTY)
                    .with_default_fmt_params(),
            )
            .finish()
    }
}

#[test]
fn accepts_comments() {
    let out = typecheck_or_panic("comments.octo", include_str!("./examples/comments.octo"));
    assert_debug_snapshot!(out);
}

#[test]
fn accepts_tour() {
    let out = typecheck_or_panic("tour.octo", include_str!("./examples/tour.octo"));
    assert_debug_snapshot!(out);
}

#[test]
fn accepts_well_founded_division() {
    let out = typecheck_or_panic(
        "wellFoundedDivision.octo",
        include_str!("./examples/wellFoundedDivision.octo"),
    );
    assert_debug_snapshot!(out);
}

#[test]
fn accepts_thunky_nat() {
    let out = typecheck_or_panic("thunkyNat.octo", include_str!("./examples/thunkyNat.octo"));
    assert_debug_snapshot!(out);
}

fn typecheck_or_panic(
    file_short_name: &str,
    file_content: &str,
) -> PrettyPrinted<(SourceMappedTerm, NormalizedType)> {
    let file_id = FileId::from_str(file_short_name);
    let tokens = file_content.lex(file_id).unwrap();
    let parsed = cst::Term::parse(tokens).unwrap();
    let mut env = Env::default();
    let out = (&parsed)
        .with_context(ContextRefs::EMPTY)
        .octomi_to_misa(&mut env)
        .unwrap_or_else(|e| {
            let e = e.with_default_fmt_params();
            panic!("{e:#?}")
        });
    PrettyPrinted(out)
}
