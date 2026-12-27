use crate::internal_prelude::*;

#[derive(Clone, Copy)]
pub enum DebNameContextRef<'a> {
    Base(DebContextRef<'a>),
    Extend(&'a Self, DebNameContextRefExtension<'a>),
}

impl DebNameContextRef<'static> {
    pub const EMPTY: Self = Self::Base(DebContextRef::Empty);
}

impl EasilyAttachableContext for DebNameContextRef<'_> {}

pub trait ToDebNameContext {
    fn to_deb_name_context(&self) -> DebNameContextRef;
}
impl ToDebNameContext for DebContext {
    fn to_deb_name_context(&self) -> DebNameContextRef {
        self.as_context_ref().into_deb_name_context()
    }
}

impl ToDebNameContext for DebContextRef<'_> {
    fn to_deb_name_context(&self) -> DebNameContextRef {
        self.into_deb_name_context()
    }
}
impl<'a> DebContextRef<'a> {
    pub fn into_deb_name_context(self) -> DebNameContextRef<'a> {
        DebNameContextRef::Base(self)
    }
}

#[derive(Clone, Copy)]
pub enum DebNameContextRefExtension<'a> {
    SingleName(&'a SoftName),
    Params(&'a [Param]),
    ParamsAndSingleName(&'a [Param], &'a SoftName),
    FieldReads(&'a [FieldRead]),
    FieldReadsAndSingleName(&'a [FieldRead], &'a SoftName),
}

pub type WithNonPrintedDebNameContextRef<'a, T> = WithNonPrintedContext<T, DebNameContextRef<'a>>;

use WithNonPrintedDebNameContextRef as WithNames;

impl<'a> DebNameContextRef<'a> {
    pub fn get_name(self, needle: Deb) -> Option<&'a SoftName> {
        match self {
            Self::Base(c) => Some(&c.get_non_shifted(needle)?.name),

            Self::Extend(left, right) => {
                if let Some(name) = right.get_name(needle) {
                    return Some(name);
                }

                left.get_name(Deb::new(needle.index_from_right - right.len()))
            }
        }
    }

    pub fn get_deb(self, needle: &SoftName) -> Option<Deb> {
        match self {
            Self::Base(c) => c.get_deb(needle),

            Self::Extend(left, right) => {
                if let Some(d) = right.get_deb(needle) {
                    return Some(d);
                }

                left.get_deb(needle).map(|d| d.upshift(right.len()))
            }
        }
    }

    pub const fn extend(&'a self, right: DebNameContextRefExtension<'a>) -> DebNameContextRef<'a> {
        DebNameContextRef::Extend(self, right)
    }
}

impl<'a> DebNameContextRefExtension<'a> {
    pub fn get_name(self, needle: Deb) -> Option<&'a SoftName> {
        match self {
            Self::SingleName(name) => {
                if needle.index_from_right == 0 {
                    Some(name)
                } else {
                    None
                }
            }

            Self::Params(params) => {
                if needle.index_from_right < params.len() {
                    let index_from_left = params.len() - 1 - needle.index_from_right;
                    Some(&params[index_from_left].name)
                } else {
                    None
                }
            }

            Self::ParamsAndSingleName(params, single_name) => {
                let single_ext = DebNameContextRefExtension::SingleName(single_name);
                if let Some(name) = single_ext.get_name(needle) {
                    return Some(name);
                }

                let needle = Deb::new(needle.index_from_right - single_ext.len());

                let params_ext = DebNameContextRefExtension::Params(params);
                params_ext.get_name(needle)
            }

            Self::FieldReads(field_reads) => {
                if needle.index_from_right < field_reads.len() {
                    let index_from_left = field_reads.len() - 1 - needle.index_from_right;
                    Some(&field_reads[index_from_left].name)
                } else {
                    None
                }
            }

            Self::FieldReadsAndSingleName(field_reads, single_name) => {
                let single_ext = DebNameContextRefExtension::SingleName(single_name);
                if let Some(name) = single_ext.get_name(needle) {
                    return Some(name);
                }

                let needle = Deb::new(needle.index_from_right - single_ext.len());

                let field_reads_ext = DebNameContextRefExtension::FieldReads(field_reads);
                field_reads_ext.get_name(needle)
            }
        }
    }

    pub fn get_deb(self, needle: &SoftName) -> Option<Deb> {
        match self {
            Self::SingleName(name) => {
                if needle == name {
                    Some(Deb::new(0))
                } else {
                    None
                }
            }

            Self::Params(params) => params.iter().rev().enumerate().find_map(|(i, param)| {
                if param.name == *needle {
                    Some(Deb::new(i))
                } else {
                    None
                }
            }),

            Self::ParamsAndSingleName(params, single_name) => {
                let single_ext = DebNameContextRefExtension::SingleName(single_name);
                if let Some(name) = single_ext.get_deb(needle) {
                    return Some(name);
                }

                let params_ext = DebNameContextRefExtension::Params(params);
                params_ext
                    .get_deb(needle)
                    .map(|d| d.upshift(single_ext.len()))
            }

            Self::FieldReads(field_reads) => {
                field_reads
                    .iter()
                    .rev()
                    .enumerate()
                    .find_map(|(i, field_read)| {
                        if field_read.name == *needle {
                            Some(Deb::new(i))
                        } else {
                            None
                        }
                    })
            }

            Self::FieldReadsAndSingleName(field_reads, single_name) => {
                let single_ext = DebNameContextRefExtension::SingleName(single_name);
                if let Some(name) = single_ext.get_deb(needle) {
                    return Some(name);
                }

                let field_reads_ext = DebNameContextRefExtension::FieldReads(field_reads);
                field_reads_ext
                    .get_deb(needle)
                    .map(|d| d.upshift(single_ext.len()))
            }
        }
    }

    pub fn len(self) -> usize {
        match self {
            Self::SingleName(_) => 1,
            Self::Params(params) => params.len(),
            Self::ParamsAndSingleName(params, _) => params.len() + 1,
            Self::FieldReads(field_reads) => field_reads.len(),
            Self::FieldReadsAndSingleName(field_reads, _) => field_reads.len() + 1,
        }
    }
}

impl<'a> WithNames<'a, &'a Term> {
    pub fn as_deb(self) -> Option<WithNames<'a, &'a SharedDeb>> {
        let t = self.without_context.as_deb()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_universe(self) -> Option<WithNames<'a, &'a SharedUniverse>> {
        let t = self.without_context.as_universe()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_ind(self) -> Option<WithNames<'a, &'a SharedInd>> {
        let t = self.without_context.as_ind()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_vcon(self) -> Option<WithNames<'a, &'a SharedVcon>> {
        let t = self.without_context.as_vcon()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_forall(self) -> Option<WithNames<'a, &'a SharedForall>> {
        let t = self.without_context.as_forall()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_func(self) -> Option<WithNames<'a, &'a SharedFunc>> {
        let t = self.without_context.as_func()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_match(self) -> Option<WithNames<'a, &'a SharedMatch>> {
        let t = self.without_context.as_match()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_call(self) -> Option<WithNames<'a, &'a SharedCall>> {
        let t = self.without_context.as_call()?;
        Some(t.with_non_printed_context(self.context))
    }

    pub fn as_stub(self) -> Option<WithNames<'a, &'a SharedStub>> {
        let t = self.without_context.as_stub()?;
        Some(t.with_non_printed_context(self.context))
    }
}

impl<'a> WithNames<'a, &'a SharedInd> {
    pub fn tags(self) -> WithNames<'a, &'a SharedArgs> {
        let t = self.without_context;
        let c = &self.context;
        (&t.tags).with_non_printed_context(*c)
    }

    pub fn selector_params(self) -> WithNames<'a, &'a SharedParams> {
        let t = self.without_context;
        let c = &self.context;
        (&t.selector_params).with_non_printed_context(*c)
    }

    pub fn vcon_defs(&'a self) -> WithNames<'a, &'a SharedVconDefs> {
        let t = self.without_context;
        let c = &self.context;
        (&t.vcon_defs).with_non_printed_context(
            c.extend(DebNameContextRefExtension::SingleName(&t.recursor_name)),
        )
    }
}

impl<'a> WithNames<'a, &'a SharedVcon> {
    pub fn type_family(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.type_family).with_non_printed_context(*c)
    }
}

impl<'a> WithNames<'a, &'a SharedForall> {
    pub fn params(self) -> WithNames<'a, &'a SharedParams> {
        let t = self.without_context;
        let c = &self.context;
        (&t.params).with_non_printed_context(*c)
    }

    pub fn output_type(&'a self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.output_type)
            .with_non_printed_context(c.extend(DebNameContextRefExtension::Params(&t.params)))
    }
}

impl<'a> WithNames<'a, &'a SharedFunc> {
    pub fn params(self) -> WithNames<'a, &'a SharedParams> {
        let t = self.without_context;
        let c = &self.context;
        (&t.params).with_non_printed_context(*c)
    }

    pub fn output_type(&'a self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.output_type)
            .with_non_printed_context(c.extend(DebNameContextRefExtension::Params(&t.params)))
    }

    pub fn output(&'a self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.output).with_non_printed_context(c.extend(
            DebNameContextRefExtension::ParamsAndSingleName(&t.params, &t.recursor_name),
        ))
    }
}

impl<'a> WithNames<'a, &'a SharedMatch> {
    pub fn matchee(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.matchee).with_non_printed_context(*c)
    }

    pub fn output_type(&'a self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.output_type).with_non_printed_context(c.extend(
            DebNameContextRefExtension::FieldReadsAndSingleName(
                &t.output_type_selector_field_reads,
                &t.output_type_matchee_param_name,
            ),
        ))
    }

    pub fn cases(self) -> WithNames<'a, &'a SharedMatchCases> {
        let t = self.without_context;
        let c = &self.context;
        (&t.cases).with_non_printed_context(*c)
    }
}

impl<'a> WithNames<'a, &'a SharedCall> {
    pub fn callee(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.callee).with_non_printed_context(*c)
    }

    pub fn args(self) -> WithNames<'a, &'a SharedArgs> {
        let t = self.without_context;
        let c = &self.context;
        (&t.args).with_non_printed_context(*c)
    }
}

impl<'a> WithNames<'a, &'a SharedStub> {
    pub fn type_(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.type_).with_non_printed_context(*c)
    }
}

impl<'a> WithNames<'a, &'a VconDef> {
    pub fn params(self) -> WithNames<'a, &'a SharedParams> {
        let t = self.without_context;
        let c = &self.context;
        (&t.params).with_non_printed_context(*c)
    }

    pub fn selector_args(&'a self) -> WithNames<'a, &'a SharedArgs> {
        let t = self.without_context;
        let c = &self.context;
        (&t.selector_args)
            .with_non_printed_context(c.extend(DebNameContextRefExtension::Params(&t.params)))
    }
}

impl<'a> WithNames<'a, &'a MatchCase> {
    pub fn output(&'a self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.output).with_non_printed_context(
            c.extend(DebNameContextRefExtension::FieldReads(&t.field_reads)),
        )
    }
}

impl<'a> WithNames<'a, &'a Param> {
    pub fn type_(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.type_).with_non_printed_context(*c)
    }
}

impl<'a> WithNames<'a, &'a Arg> {
    pub fn value(self) -> WithNames<'a, &'a Term> {
        let t = self.without_context;
        let c = &self.context;
        (&t.value).with_non_printed_context(*c)
    }
}

pub struct WithDebNameContextRefIterator<S> {
    sequence: S,
    next_index: usize,
}

macro_rules! impl_iter {
    ($Seq:ty, $Item:ty) => {
        impl<'a> Iterator for WithDebNameContextRefIterator<WithNames<'a, &'a $Seq>> {
            type Item = WithNames<'a, &'a $Item>;

            fn next(&mut self) -> Option<Self::Item> {
                let item = self.sequence.get(self.next_index)?;
                self.next_index += 1;
                Some(item)
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                let n = self.remaining_item_count();
                (n, Some(n))
            }
        }

        impl<'a> ExactSizeIterator for WithDebNameContextRefIterator<WithNames<'a, &'a $Seq>> {}

        impl<'a> WithDebNameContextRefIterator<WithNames<'a, &'a $Seq>> {
            fn remaining_item_count(&self) -> usize {
                self.sequence.len().saturating_sub(self.next_index)
            }
        }

        impl<'a> IntoIterator for WithNames<'a, &'a $Seq> {
            type Item = WithNames<'a, &'a $Item>;
            type IntoIter = WithDebNameContextRefIterator<WithNames<'a, &'a $Seq>>;

            fn into_iter(self) -> Self::IntoIter {
                WithDebNameContextRefIterator {
                    sequence: self,
                    next_index: 0,
                }
            }
        }
    };
}

macro_rules! impl_non_dependent_seq {
    ($Seq:ty, $Item:ty) => {
        impl<'a> WithNames<'a, &'a $Seq> {
            pub fn len(self) -> usize {
                let t = self.without_context;
                t.len()
            }

            pub fn is_empty(self) -> bool {
                self.len() == 0
            }

            pub fn get(self, index: usize) -> Option<WithNames<'a, &'a $Item>> {
                let t = self.without_context;
                let c = &self.context;

                let item = t.get(index)?;
                Some(item.with_non_printed_context(*c))
            }
        }

        impl_iter!($Seq, $Item);
    };
}

impl_non_dependent_seq!(SharedVconDefs, VconDef);
impl_non_dependent_seq!(SharedMatchCases, MatchCase);
impl_non_dependent_seq!(SharedArgs, Arg);

impl<'a> WithNames<'a, &'a SharedParams> {
    pub fn len(self) -> usize {
        let t = self.without_context;
        t.len()
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    pub fn get(&'a self, index: usize) -> Option<WithNames<'a, &'a Param>> {
        let t = self.without_context;
        let c = &self.context;

        let item = t.get(index)?;
        Some(
            item.with_non_printed_context(
                c.extend(DebNameContextRefExtension::Params(&t[..index])),
            ),
        )
    }
}

impl<'a> Iterator for WithDebNameContextRefIterator<&'a WithNames<'a, &'a SharedParams>> {
    type Item = WithNames<'a, &'a Param>;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.sequence.get(self.next_index)?;
        self.next_index += 1;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_item_count();
        (n, Some(n))
    }
}

impl<'a> ExactSizeIterator for WithDebNameContextRefIterator<&'a WithNames<'a, &'a SharedParams>> {}

impl<'a> WithDebNameContextRefIterator<&'a WithNames<'a, &'a SharedParams>> {
    fn remaining_item_count(&self) -> usize {
        self.sequence.len().saturating_sub(self.next_index)
    }
}

impl<'a> IntoIterator for &'a WithNames<'a, &'a SharedParams> {
    type Item = WithNames<'a, &'a Param>;
    type IntoIter = WithDebNameContextRefIterator<&'a WithNames<'a, &'a SharedParams>>;

    fn into_iter(self) -> Self::IntoIter {
        WithDebNameContextRefIterator {
            sequence: self,
            next_index: 0,
        }
    }
}

// TODO: Implement Debug for DebNameContextRef.
