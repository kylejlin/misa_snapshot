use crate::internal_prelude::*;

// TODO: See if we can terminate the deb search early
// based on the haystack's deb set.

pub trait FindDebOccurrences {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb>;
}

impl FindDebOccurrences for PavedTermRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        let path = self.path;
        match self.without_path {
            Term::Deb(t) => {
                if needle == ***t {
                    vec![t.with_path(path).to_owned_paved()]
                } else {
                    vec![]
                }
            }

            Term::Universe(_) => vec![],

            Term::Ind(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Vcon(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Forall(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Func(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Match(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Call(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Stub(t) => t.with_path(path).find_occurrences_of(needle),
        }
    }
}

impl FindDebOccurrences for PavedIndRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.tags()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(self.selector_params().find_occurrences_of(needle))
            .chain(self.vcon_defs().find_occurrences_of(needle.upshift(1)))
            .collect()
    }
}

impl FindDebOccurrences for PavedVconRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.type_family().find_occurrences_of(needle)
    }
}

impl FindDebOccurrences for PavedForallRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.params()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(
                self.output_type()
                    .find_occurrences_of(needle.upshift(self.without_path.params.len())),
            )
            .collect()
    }
}

impl FindDebOccurrences for PavedFuncRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.params()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(
                self.output_type()
                    .find_occurrences_of(needle.upshift(self.without_path.params.len())),
            )
            .chain(
                self.output()
                    .find_occurrences_of(needle.upshift(self.without_path.params.len() + 1)),
            )
            .collect()
    }
}

impl FindDebOccurrences for PavedMatchRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.matchee()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(self.output_type().find_occurrences_of(
                needle.upshift(self.without_path.asserted_output_type_arity()),
            ))
            .chain(self.cases().find_occurrences_of(needle))
            .collect()
    }
}

impl FindDebOccurrences for PavedCallRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.callee()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(self.args().find_occurrences_of(needle))
            .collect()
    }
}

impl FindDebOccurrences for PavedStubRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.type_().find_occurrences_of(needle)
    }
}

impl FindDebOccurrences for PavedVconDefsRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.into_iter()
            .flat_map(|vcon_def| vcon_def.find_occurrences_of(needle))
            .collect()
    }
}

impl FindDebOccurrences for PavedMatchCasesRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.into_iter()
            .flat_map(|case| case.find_occurrences_of(needle))
            .collect()
    }
}

impl FindDebOccurrences for PavedParamsRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.into_iter()
            .enumerate()
            .flat_map(|(i, param)| param.find_occurrences_of(needle.upshift(i)))
            .collect()
    }
}

impl FindDebOccurrences for PavedArgsRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.into_iter()
            .flat_map(|arg| arg.find_occurrences_of(needle))
            .collect()
    }
}

impl FindDebOccurrences for PavedVconDefRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.params()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(
                self.selector_args()
                    .find_occurrences_of(needle.upshift(self.without_path.params.len())),
            )
            .collect()
    }
}

impl FindDebOccurrences for PavedMatchCaseRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.output()
            .find_occurrences_of(needle.upshift(self.without_path.field_reads.len()))
    }
}

impl FindDebOccurrences for PavedParamRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.type_().find_occurrences_of(needle)
    }
}

impl FindDebOccurrences for PavedArgRef<'_> {
    fn find_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.value().find_occurrences_of(needle)
    }
}

pub trait FindNonStrictlyPositiveDebOccurrences {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb>;
}

impl FindNonStrictlyPositiveDebOccurrences for PavedTermRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        let path = self.path;
        match self.without_path {
            Term::Deb(_) | Term::Universe(_) => vec![],

            Term::Ind(t) => t
                .with_path(path)
                .find_non_strictly_positive_occurrences_of(needle),
            Term::Forall(t) => t
                .with_path(path)
                .find_non_strictly_positive_occurrences_of(needle),
            Term::Call(t) => t
                .with_path(path)
                .find_non_strictly_positive_occurrences_of(needle),

            // For the rest of the variants, _every_ recursor is non-strictly-positive.
            // Therefore, we can simply delegate to FindDebOccurrences.
            Term::Vcon(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Func(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Match(t) => t.with_path(path).find_occurrences_of(needle),
            Term::Stub(t) => t.with_path(path).find_occurrences_of(needle),
        }
    }
}

impl FindNonStrictlyPositiveDebOccurrences for PavedIndRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.tags()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(self.selector_params().find_occurrences_of(needle))
            .chain(
                self.vcon_defs()
                    .find_non_strictly_positive_occurrences_of(needle.upshift(1)),
            )
            .collect()
    }
}

impl FindNonStrictlyPositiveDebOccurrences for PavedForallRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.params()
            .find_occurrences_of(needle)
            .into_iter()
            .chain(
                self.output_type()
                    .find_non_strictly_positive_occurrences_of(
                        needle.upshift(self.without_path.params.len()),
                    ),
            )
            .collect()
    }
}

impl FindNonStrictlyPositiveDebOccurrences for PavedCallRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.callee()
            .find_non_strictly_positive_occurrences_of(needle)
            .into_iter()
            .chain(self.args().find_occurrences_of(needle))
            .collect()
    }
}

impl FindNonStrictlyPositiveDebOccurrences for PavedVconDefsRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.into_iter()
            .flat_map(|vcon_def| vcon_def.find_non_strictly_positive_occurrences_of(needle))
            .collect()
    }
}

impl FindNonStrictlyPositiveDebOccurrences for PavedVconDefRef<'_> {
    fn find_non_strictly_positive_occurrences_of(self, needle: Deb) -> Vec<PavedDeb> {
        self.params()
            .into_iter()
            .enumerate()
            .flat_map(|(i, param)| {
                param
                    .type_()
                    .find_non_strictly_positive_occurrences_of(needle.upshift(i))
            })
            .chain(
                self.selector_args()
                    .find_occurrences_of(needle.upshift(self.without_path.params.len())),
            )
            .collect()
    }
}
