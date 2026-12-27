use crate::internal_prelude::*;

// TODO: See if we can terminate the recursion check early
// based on the checkee's deb set.

#[derive(Clone)]
pub enum IllegalFuncRecursorOccurrence {
    FuncRecursorNotCallee(PavedDeb),
    FuncRecursorInNonRecursiveFunc(PavedDeb),
    FuncRecursorCalledWithNonSmallerArg {
        func_recursor: PavedDeb,
        arg: PavedArg,
    },
}

pub struct FuncRecursionChecker<'a> {
    pub decreasing_index: Option<usize>,
    pub arity: usize,
    pub output: Normalized<&'a Term>,
}

impl FuncRecursionChecker<'_> {
    /// NOTE: The returned vec does not contain _every_ occurrence of an illegal func recursor;
    /// it only contains illegal occurrences of the func recursor associated with `self`.
    pub fn illegal_occurrences_of_current_func_recursor(
        self,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let deb_restriction = self.deb_restriction();
        let bounds = self.initial_output_owned_context();
        let context = bounds.as_slice().into();

        self.output
            .into_inner()
            .with_path(TermPathRef::EMPTY)
            .find_illegal_occurrences(deb_restriction, context)
    }

    fn deb_restriction(&self) -> DebAccessRestriction {
        let rule = if let Some(d) = self.decreasing_index {
            AccessRule::MustCallWithDecreasingArgAtIndex(d)
        } else {
            AccessRule::CannotAccess
        };

        DebAccessRestriction {
            restricted_debruijn_level: self.arity,
            rule,
        }
    }

    fn initial_output_owned_context(&self) -> Vec<SizeBound> {
        let validated_decreasing_index = self.decreasing_index.filter(|i| *i < self.arity);

        (0..self.arity + 1)
            .map(|i| {
                if Some(i) == validated_decreasing_index {
                    SizeBound::SmallerThanOrEqualToDecreasingParam
                } else {
                    SizeBound::Unbounded
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy)]
enum Context<'a> {
    Empty,
    Extend(&'a Context<'a>, &'a [SizeBound]),
}

impl<'a> From<&'a [SizeBound]> for Context<'a> {
    fn from(bounds: &'a [SizeBound]) -> Self {
        if bounds.is_empty() {
            Context::Empty
        } else {
            Context::Extend(&Context::Empty, bounds)
        }
    }
}

impl Context<'_> {
    fn len(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Extend(parent, bounds) => parent.len() + bounds.len(),
        }
    }

    fn extend<'a>(&'a self, bounds: &'a [SizeBound]) -> Context<'a> {
        Context::Extend(self, bounds)
    }
}

impl Deb {
    fn debruijn_level(self, context: Context) -> Option<usize> {
        context
            .len()
            .checked_sub(1)?
            .checked_sub(self.index_from_right)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SizeBound {
    StrictlySmallerThanDecreasingParam,
    SmallerThanOrEqualToDecreasingParam,
    Unbounded,
}

impl SizeBound {
    fn strictly_smaller(self) -> Self {
        match self {
            Self::Unbounded | Self::StrictlySmallerThanDecreasingParam => self,

            Self::SmallerThanOrEqualToDecreasingParam => Self::StrictlySmallerThanDecreasingParam,
        }
    }

    fn into_usize_for_comparison(self) -> usize {
        match self {
            Self::StrictlySmallerThanDecreasingParam => 0,
            Self::SmallerThanOrEqualToDecreasingParam => 1,
            Self::Unbounded => 2,
        }
    }
}

impl Ord for SizeBound {
    fn cmp(&self, other: &Self) -> Ordering {
        self.into_usize_for_comparison()
            .cmp(&other.into_usize_for_comparison())
    }
}

impl PartialOrd for SizeBound {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy)]
struct DebAccessRestriction {
    restricted_debruijn_level: usize,
    rule: AccessRule,
}

#[derive(Debug, Clone, Copy)]
enum AccessRule {
    CannotAccess,
    MustCallWithDecreasingArgAtIndex(usize),
}

trait FindIllegalFuncRecursorOccurrences {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence>;
}

impl FindIllegalFuncRecursorOccurrences for PavedTermRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let path = self.path;
        match self.without_path {
            Term::Deb(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Ind(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Vcon(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Forall(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Func(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Match(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Call(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),
            Term::Stub(t) => t
                .with_path(path)
                .find_illegal_occurrences(deb_restriction, context),

            Term::Universe(_) => vec![],
        }
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedDebRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let debruijn_level = self.without_path.core.debruijn_level(context);
        if debruijn_level == Some(deb_restriction.restricted_debruijn_level) {
            return match deb_restriction.rule {
                AccessRule::CannotAccess => {
                    vec![
                        IllegalFuncRecursorOccurrence::FuncRecursorInNonRecursiveFunc(
                            self.to_owned_paved(),
                        ),
                    ]
                }
                AccessRule::MustCallWithDecreasingArgAtIndex(_) => {
                    vec![IllegalFuncRecursorOccurrence::FuncRecursorNotCallee(
                        self.to_owned_paved(),
                    )]
                }
            };
        }

        vec![]
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedIndRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let ind = &self.without_path.core;

        let mut out = vec![];

        for tag in self.tags() {
            out.extend(
                tag.value()
                    .find_illegal_occurrences(deb_restriction, context),
            );
        }

        let max_vcon_arity = ind.max_vcon_def_arity().unwrap_or(0);
        let vec_of_unbounded = vec![
            SizeBound::Unbounded;
            (self.selector_params().len().saturating_sub(1))
                .max(1 + max_vcon_arity)
        ];

        for (i, param) in self.selector_params().into_iter().enumerate() {
            let c = context.extend(&vec_of_unbounded[..i]);
            out.extend(param.type_().find_illegal_occurrences(deb_restriction, c));
        }

        for vcon_def in self.vcon_defs() {
            for (i, param) in vcon_def.params().into_iter().enumerate() {
                let c = context.extend(&vec_of_unbounded[..1 + i]);
                out.extend(param.type_().find_illegal_occurrences(deb_restriction, c));
            }

            for arg in vcon_def.selector_args() {
                let vcon_arity = vcon_def.params().len();
                let c = context.extend(&vec_of_unbounded[..1 + vcon_arity]);
                out.extend(arg.value().find_illegal_occurrences(deb_restriction, c));
            }
        }

        out
    }
}

impl IndCore {
    fn max_vcon_def_arity(&self) -> Option<usize> {
        self.vcon_defs
            .core
            .iter()
            .map(|vcon_def| vcon_def.params.core.len())
            .max()
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedVconRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        self.type_family()
            .find_illegal_occurrences(deb_restriction, context)
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedForallRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let mut out = vec![];

        let vec_of_unbounded = vec![SizeBound::Unbounded; self.params().len()];

        for (i, param) in self.params().into_iter().enumerate() {
            let c = context.extend(&vec_of_unbounded[..i]);
            out.extend(param.type_().find_illegal_occurrences(deb_restriction, c));
        }

        let output_type_context = context.extend(&vec_of_unbounded);
        out.extend(
            self.output_type()
                .find_illegal_occurrences(deb_restriction, output_type_context),
        );

        out
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedFuncRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        self.find_illegal_occurrences_using_output_context_extension(
            &vec![SizeBound::Unbounded; self.params().len() + 1],
            deb_restriction,
            context,
        )
    }
}

impl PavedFuncRef<'_> {
    fn find_illegal_occurrences_using_output_context_extension(
        &self,
        output_context_extension: &[SizeBound],
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let mut errors = vec![];

        for (i, param) in self.params().into_iter().enumerate() {
            let c = context.extend(&output_context_extension[..i]);
            errors.extend(param.type_().find_illegal_occurrences(deb_restriction, c));
        }

        let output_type_context = context.extend(&output_context_extension[..self.params().len()]);
        errors.extend(
            self.output_type()
                .find_illegal_occurrences(deb_restriction, output_type_context),
        );

        let output_context = context.extend(&output_context_extension);
        errors.extend(
            self.output()
                .find_illegal_occurrences(deb_restriction, output_context),
        );

        errors
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedMatchRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        original_context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        let mut out = vec![];

        out.extend(
            self.matchee()
                .find_illegal_occurrences(deb_restriction, original_context),
        );

        let vec_of_unbounded =
            vec![SizeBound::Unbounded; self.without_path.core.asserted_output_type_arity()];
        let output_type_context = original_context.extend(&vec_of_unbounded);
        out.extend(
            self.output_type()
                .find_illegal_occurrences(deb_restriction, output_type_context),
        );

        let max_case_arity = self.without_path.core.max_case_arity().unwrap_or(0);

        let matchee_bound = self.without_path.matchee.size_bound(original_context);
        let case_param_bound = matchee_bound.strictly_smaller();
        let case_param_bounds = vec![case_param_bound.strictly_smaller(); max_case_arity];

        for case in self.cases() {
            let case_arity = case.field_reads().len();
            let c = original_context.extend(&case_param_bounds[..case_arity]);
            out.extend(case.output().find_illegal_occurrences(deb_restriction, c));
        }

        out
    }
}

impl MatchCore {
    fn max_case_arity(&self) -> Option<usize> {
        self.cases
            .core
            .iter()
            .map(|case| case.field_reads.core.len())
            .max()
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedCallRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        self.find_illegal_occurrences_in_callee(deb_restriction, context)
            .into_iter()
            .chain(self.args().into_iter().flat_map(|arg| {
                arg.value()
                    .find_illegal_occurrences(deb_restriction, context)
            }))
            .collect()
    }
}

impl PavedCallRef<'_> {
    fn find_illegal_occurrences_in_callee(
        &self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        if let Some(errors) = self.find_illegal_occurrences_in_callee_if_callee_is_restricted_deb(
            deb_restriction,
            context,
        ) {
            return errors;
        }

        if let Some(errors) =
            self.find_illegal_occurrences_in_callee_if_callee_is_func(deb_restriction, context)
        {
            return errors;
        }

        self.callee()
            .find_illegal_occurrences(deb_restriction, context)
    }

    /// Returns `None` if the callee is not the restricted deb.
    fn find_illegal_occurrences_in_callee_if_callee_is_restricted_deb(
        &self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Option<Vec<IllegalFuncRecursorOccurrence>> {
        let callee = self.callee().as_deb()?;

        if callee.without_path.debruijn_level(context)
            != Some(deb_restriction.restricted_debruijn_level)
        {
            return None;
        }

        let args = self.args();
        let arg_count = args.len();

        Some(match deb_restriction.rule {
            AccessRule::CannotAccess => {
                vec![
                    IllegalFuncRecursorOccurrence::FuncRecursorInNonRecursiveFunc(
                        callee.to_owned_paved(),
                    ),
                ]
            }

            AccessRule::MustCallWithDecreasingArgAtIndex(decreasing_arg_index) => {
                if decreasing_arg_index < arg_count
                    && args.without_path[decreasing_arg_index]
                        .value
                        .size_bound(context)
                        != SizeBound::StrictlySmallerThanDecreasingParam
                {
                    vec![
                        IllegalFuncRecursorOccurrence::FuncRecursorCalledWithNonSmallerArg {
                            func_recursor: callee.to_owned_paved(),
                            arg: args.get(decreasing_arg_index).unwrap().to_owned_paved(),
                        },
                    ]
                } else {
                    vec![]
                }
            }
        })
    }

    /// Returns `None` if the callee is not a `Func`.
    fn find_illegal_occurrences_in_callee_if_callee_is_func(
        &self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Option<Vec<IllegalFuncRecursorOccurrence>> {
        let callee = self.callee().as_func()?;

        let callee_output_extension = self
            .without_path
            .callee_func_output_context_extension(callee.without_path, context);
        Some(
            callee.find_illegal_occurrences_using_output_context_extension(
                &callee_output_extension,
                deb_restriction,
                context,
            ),
        )
    }
}

impl FindIllegalFuncRecursorOccurrences for PavedStubRef<'_> {
    fn find_illegal_occurrences(
        self,
        deb_restriction: DebAccessRestriction,
        context: Context,
    ) -> Vec<IllegalFuncRecursorOccurrence> {
        self.type_()
            .find_illegal_occurrences(deb_restriction, context)
    }
}

trait GetSizeBound {
    fn size_bound(&self, context: Context) -> SizeBound;
}

impl GetSizeBound for Term {
    fn size_bound(&self, context: Context) -> SizeBound {
        match self {
            Term::Deb(t) => t.size_bound(context),
            Term::Func(t) => t.size_bound(context),
            Term::Match(t) => t.size_bound(context),
            Term::Call(t) => t.size_bound(context),

            Term::Universe(_) | Term::Ind(_) | Term::Vcon(_) | Term::Forall(_) | Term::Stub(_) => {
                SizeBound::Unbounded
            }
        }
    }
}

impl GetSizeBound for Deb {
    fn size_bound(&self, context: Context) -> SizeBound {
        match context {
            Context::Empty => SizeBound::Unbounded,

            Context::Extend(left, right) => {
                if self.index_from_right < right.len() {
                    right[right.len() - 1 - self.index_from_right]
                } else {
                    Deb::new(self.index_from_right - right.len()).size_bound(*left)
                }
            }
        }
    }
}

impl GetSizeBound for Func {
    fn size_bound(&self, context: Context) -> SizeBound {
        let extension = vec![SizeBound::Unbounded; self.params.len() + 1];
        self.output.size_bound(context.extend(&extension))
    }
}

impl GetSizeBound for Match {
    fn size_bound(&self, context: Context) -> SizeBound {
        let matchee_bound = self.matchee.size_bound(context);
        let case_param_bound = matchee_bound.strictly_smaller();
        let case_param_bounds = vec![case_param_bound; self.max_case_arity().unwrap_or(0)];

        self.cases
            .iter()
            .map(|case| {
                let case = case;
                let case_output_context =
                    context.extend(&case_param_bounds[..case.field_reads.len()]);
                case.output.size_bound(case_output_context)
            })
            .max()
            .unwrap_or(SizeBound::StrictlySmallerThanDecreasingParam)
    }
}

impl GetSizeBound for Call {
    fn size_bound(&self, context: Context) -> SizeBound {
        if let Term::Func(callee) = &self.callee {
            let callee_output_context_extension =
                self.callee_func_output_context_extension(callee, context);
            let callee_output_context = context.extend(&callee_output_context_extension);
            return callee.output.size_bound(callee_output_context);
        }

        match self.callee.size_bound(context) {
            SizeBound::StrictlySmallerThanDecreasingParam => {
                SizeBound::StrictlySmallerThanDecreasingParam
            }

            SizeBound::SmallerThanOrEqualToDecreasingParam | SizeBound::Unbounded => {
                SizeBound::Unbounded
            }
        }
    }
}

impl Call {
    fn callee_func_output_context_extension(
        &self,
        callee: &Func,
        context: Context,
    ) -> Vec<SizeBound> {
        let decreasing_index = callee.decreasing_index;

        let arg_count = self.args.len();

        let callee_context_extension = (0..callee.params.len())
            .map(|i| {
                if i < arg_count && Some(i) == decreasing_index {
                    self.args[i].value.size_bound(context)
                } else {
                    SizeBound::Unbounded
                }
            })
            .chain(
                // For the recursor:
                iter::once(SizeBound::Unbounded),
            )
            .collect();

        callee_context_extension
    }
}
