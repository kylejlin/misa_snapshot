use super::*;

pub struct KozoParser<'a> {
    remaining_input: KozoParserRemainingInput<'a>,
    cache: KozoParserCache,
}

struct KozoParserRemainingInput<'a> {
    name: InputSection<'a>,
    field_reads: InputSection<'a>,
    term: InputSection<'a>,
    vcon_defs: InputSection<'a>,
    match_cases: InputSection<'a>,
    params: InputSection<'a>,
    args: InputSection<'a>,
}

struct KozoParserCache {
    name: Vec<SharedName>,
    field_reads: Vec<SharedFieldReads>,
    term: Vec<Term>,
    vcon_defs: Vec<SharedVconDefs>,
    match_cases: Vec<SharedMatchCases>,
    params: Vec<SharedParams>,
    args: Vec<SharedArgs>,
}

impl KozoParserCache {
    fn new() -> Self {
        Self {
            name: vec![],
            field_reads: vec![],
            term: vec![],
            vcon_defs: vec![],
            match_cases: vec![],
            params: vec![],
            args: vec![],
        }
    }
}

struct InputSection<'a> {
    end_index: GlobalIndex,
    remaining_input: &'a [u8],
    section_id: SectionId,
}

#[derive(Debug, Clone, Copy)]
pub struct WithSourceStartIndex<T> {
    pub parsed: T,
    pub source_start: GlobalIndex,
}

/// Represents the position in the Root Section.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalIndex {
    pub raw: usize,
}
impl GlobalIndex {
    const fn new(raw: usize) -> Self {
        Self { raw }
    }

    const fn offset(self, offset: usize) -> Self {
        Self {
            raw: self.raw + offset,
        }
    }
}
impl Debug for GlobalIndex {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("GlobalIndex").field(&self.raw).finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SectionId {
    Root,
    Name,
    FieldReads,
    Term,
    VconDefs,
    MatchCases,
    Params,
    Args,
}

#[derive(Debug, Clone)]
pub enum KozoParseError {
    InvalidByte(InvalidByteError),
    UsizeTooSmall(UsizeTooSmallError),
    BadNameIndex(BadNameIndexError),
    BadFieldReadsIndex(BadFieldReadsIndexError),
    BadTermIndex(BadTermIndexError),
    UnexpectedEndOfSection(UnexpectedEndOfSectionError),
    UnexpectedExtraBytes(UnexpectedExtraBytesError),
    TermSectionLenIsZero(TermSectionLenIsZeroError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvalidByteError {
    pub byte_index: GlobalIndex,
}
impl From<InvalidByteError> for KozoParseError {
    fn from(value: InvalidByteError) -> Self {
        Self::InvalidByte(value)
    }
}

#[derive(Debug, Clone)]
pub struct UsizeTooSmallError {
    pub attempted_convertee: u64,
    pub usize_max: u64,
    pub byte_index: GlobalIndex,
}
impl From<UsizeTooSmallError> for KozoParseError {
    fn from(value: UsizeTooSmallError) -> Self {
        Self::UsizeTooSmall(value)
    }
}

#[derive(Debug, Clone)]
pub struct BadNameIndexError {
    pub name_index: WithSourceStartIndex<NameIndex>,
}
impl From<BadNameIndexError> for KozoParseError {
    fn from(value: BadNameIndexError) -> Self {
        Self::BadNameIndex(value)
    }
}

#[derive(Debug, Clone)]
pub struct BadFieldReadsIndexError {
    pub field_reads_index: WithSourceStartIndex<FieldReadsIndex>,
}
impl From<BadFieldReadsIndexError> for KozoParseError {
    fn from(value: BadFieldReadsIndexError) -> Self {
        Self::BadFieldReadsIndex(value)
    }
}

#[derive(Debug, Clone)]
pub struct BadTermIndexError {
    pub term_index: WithSourceStartIndex<TermIndex>,
}
impl From<BadTermIndexError> for KozoParseError {
    fn from(value: BadTermIndexError) -> Self {
        Self::BadTermIndex(value)
    }
}

#[derive(Debug, Clone)]
pub struct UnexpectedEndOfSectionError {
    pub end_index: GlobalIndex,
    pub section_id: SectionId,
}
impl From<UnexpectedEndOfSectionError> for KozoParseError {
    fn from(value: UnexpectedEndOfSectionError) -> Self {
        Self::UnexpectedEndOfSection(value)
    }
}

#[derive(Debug, Clone)]
pub struct UnexpectedExtraBytesError {
    pub extra_bytes: Vec<u8>,
    pub extra_bytes_start_index: GlobalIndex,
    pub section_id: SectionId,
}
impl From<UnexpectedExtraBytesError> for KozoParseError {
    fn from(value: UnexpectedExtraBytesError) -> Self {
        Self::UnexpectedExtraBytes(value)
    }
}

#[derive(Debug, Clone)]
pub struct TermSectionLenIsZeroError;
impl From<TermSectionLenIsZeroError> for KozoParseError {
    fn from(value: TermSectionLenIsZeroError) -> Self {
        Self::TermSectionLenIsZero(value)
    }
}

impl<'a> KozoParser<'a> {
    pub fn new(entire_input: &'a [u8]) -> Result<Self, KozoParseError> {
        let mut remaining_input = InputSection {
            remaining_input: entire_input,
            end_index: GlobalIndex::new(entire_input.len()),
            section_id: SectionId::Root,
        };

        let header = CurrentFileHeader;
        remaining_input.consume_exact_sequence(header.fixed_len_magic_number().iter().copied())?;
        remaining_input
            .consume_exact_sequence(header.fixed_len_version_number().iter().copied())?;

        let name_section_len = remaining_input.consume_usize()?;
        let field_reads_section_len = remaining_input.consume_usize()?;
        let term_section_len = remaining_input.consume_usize()?;
        let vcon_defs_section_len = remaining_input.consume_usize()?;
        let match_cases_section_len = remaining_input.consume_usize()?;
        let params_section_len = remaining_input.consume_usize()?;
        let args_section_len = remaining_input.consume_usize()?;

        if term_section_len == 0 {
            return Err(TermSectionLenIsZeroError.into());
        }

        let name_section =
            remaining_input.consume_subsection_of_len(name_section_len, SectionId::Name)?;
        let field_reads_section = remaining_input
            .consume_subsection_of_len(field_reads_section_len, SectionId::FieldReads)?;
        let term_section =
            remaining_input.consume_subsection_of_len(term_section_len, SectionId::Term)?;
        let vcon_defs_section = remaining_input
            .consume_subsection_of_len(vcon_defs_section_len, SectionId::VconDefs)?;
        let match_cases_section = remaining_input
            .consume_subsection_of_len(match_cases_section_len, SectionId::MatchCases)?;
        let params_section =
            remaining_input.consume_subsection_of_len(params_section_len, SectionId::Params)?;
        let args_section =
            remaining_input.consume_subsection_of_len(args_section_len, SectionId::Args)?;

        let initial_remaining_input = KozoParserRemainingInput {
            name: name_section,
            field_reads: field_reads_section,
            term: term_section,
            vcon_defs: vcon_defs_section,
            match_cases: match_cases_section,
            params: params_section,
            args: args_section,
        };

        Ok(Self {
            remaining_input: initial_remaining_input,
            cache: KozoParserCache::new(),
        })
    }

    pub fn parse(mut self, env: &mut Env) -> Result<Term, KozoParseError> {
        while !self.remaining_input.name.is_empty() {
            let parsed = self.consume_name(env)?;
            self.cache.name.push(parsed);
        }

        while !self.remaining_input.field_reads.is_empty() {
            let parsed = self.consume_field_reads(env)?;
            self.cache.field_reads.push(parsed);
        }

        while !self.remaining_input.term.is_empty() {
            self.read_and_cache_term(env)?;
        }

        self.remaining_input.vcon_defs.assert_empty()?;
        self.remaining_input.match_cases.assert_empty()?;
        self.remaining_input.params.assert_empty()?;
        self.remaining_input.args.assert_empty()?;

        let last_term = self.cache.term.pop().unwrap();
        Ok(last_term)
    }

    fn consume_name(&mut self, env: &mut Env) -> Result<SharedName, KozoParseError> {
        let remaining_input = &mut self.remaining_input.name;
        let str_len = remaining_input.consume_usize()?;
        let unchecked_str_bytes_start_index = remaining_input.current_index();
        let (unchecked_str_bytes, _) = remaining_input.consume_slice(str_len)?;

        let s = match std::str::from_utf8(unchecked_str_bytes) {
            Ok(v) => v,
            Err(e) => {
                let i = e.valid_up_to();
                return Err(InvalidByteError {
                    byte_index: unchecked_str_bytes_start_index.offset(i),
                }
                .into());
            }
        };

        Ok(NameCore {
            value: s.to_string(),
        }
        .wrap_core(env))
    }

    fn consume_field_reads(&mut self, env: &mut Env) -> Result<SharedFieldReads, KozoParseError> {
        let remaining_input = &mut self.remaining_input.field_reads;
        let field_read_count = remaining_input.consume_usize()?;

        let mut out: Vec<FieldRead> = Vec::with_capacity(field_read_count);
        for _ in 0..field_read_count {
            let asserted_label = self
                .cache
                .get_hard_name(remaining_input.consume_name_index()?)?;
            let name = self
                .cache
                .get_soft_name(remaining_input.consume_name_index()?)?;
            out.push(FieldRead {
                asserted_label,
                name,
            });
        }

        Ok(out.wrap_core(env))
    }

    fn read_and_cache_term(&mut self, env: &mut Env) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;

        let term_kind = remaining_input.consume_term_kind()?;

        match term_kind {
            TermKind::Deb => self.read_and_cache_deb_assuming_term_kind_was_consumed(env),
            TermKind::Universe => self.read_and_cache_universe_assuming_term_kind_was_consumed(env),
            TermKind::Ind => self.read_and_cache_ind_assuming_term_kind_was_consumed(env),
            TermKind::Vcon => self.read_and_cache_vcon_assuming_term_kind_was_consumed(env),
            TermKind::Forall => self.read_and_cache_forall_assuming_term_kind_was_consumed(env),
            TermKind::Func => self.read_and_cache_func_assuming_term_kind_was_consumed(env),
            TermKind::Match => self.read_and_cache_match_assuming_term_kind_was_consumed(env),
            TermKind::Call => self.read_and_cache_call_assuming_term_kind_was_consumed(env),
            TermKind::Stub => self.read_and_cache_stub_assuming_term_kind_was_consumed(env),
        }
    }

    fn read_and_cache_deb_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let parsed = Deb {
            index_from_right: remaining_input.consume_usize()?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_universe_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let parsed = remaining_input.consume_universe()?.wrap_core(env).upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_ind_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let tags_index = remaining_input.consume_args_index()?;
        let hard_name_index = remaining_input.consume_name_index()?;
        let selector_params_index = remaining_input.consume_params_index()?;
        let universe = remaining_input.consume_universe()?.wrap_core(env);
        let recursor_name_index = remaining_input.consume_name_index()?;
        let vcon_defs_index = remaining_input.consume_vcon_defs_index()?;

        let parsed = IndCore {
            tags: self.try_get_args(tags_index, env)?,
            hard_name: self.cache.get_hard_name(hard_name_index)?,
            selector_params: self.try_get_params(selector_params_index, env)?,
            universe,
            recursor_name: self.cache.get_soft_name(recursor_name_index)?,
            vcon_defs: self.try_get_vcon_defs(vcon_defs_index, env)?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_vcon_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let variant_index = remaining_input.consume_usize()?;
        let asserted_variant_name_index = remaining_input.consume_name_index()?;
        let type_family_index = remaining_input.consume_term_index()?;

        let parsed = VconCore {
            variant_index,
            asserted_variant_name: self.cache.get_hard_name(asserted_variant_name_index)?,
            type_family: self.cache.get_term(type_family_index)?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_forall_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let params_index = remaining_input.consume_params_index()?;
        let output_type_index = remaining_input.consume_term_index()?;

        let parsed = ForallCore {
            params: self.try_get_params(params_index, env)?,
            output_type: self.cache.get_term(output_type_index)?,
        }
        .without_niladic_check()
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_func_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let params_index = remaining_input.consume_params_index()?;
        let decreasing_index = remaining_input.consume_optional_usize()?;
        let output_type_index = remaining_input.consume_term_index()?;
        let recursor_name_index = remaining_input.consume_name_index()?;
        let output_index = remaining_input.consume_term_index()?;

        let parsed = FuncCore {
            params: self.try_get_params(params_index, env)?,
            decreasing_index,
            output_type: self.cache.get_term(output_type_index)?,
            recursor_name: self.cache.get_soft_name(recursor_name_index)?,
            output: self.cache.get_term(output_index)?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_match_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let matchee_index = remaining_input.consume_term_index()?;
        let output_type_selector_field_reads_index = remaining_input.consume_field_reads_index()?;
        let output_type_matchee_param_name_index = remaining_input.consume_name_index()?;
        let output_type_index = remaining_input.consume_term_index()?;
        let cases_index = remaining_input.consume_match_cases_index()?;

        let parsed = MatchCore {
            matchee: self.cache.get_term(matchee_index)?,
            output_type_selector_field_reads: self
                .cache
                .get_field_reads(output_type_selector_field_reads_index)?,
            output_type_matchee_param_name: self
                .cache
                .get_soft_name(output_type_matchee_param_name_index)?,
            output_type: self.cache.get_term(output_type_index)?,
            cases: self.try_get_match_cases(cases_index, env)?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_call_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let callee_index = remaining_input.consume_term_index()?;
        let args_index = remaining_input.consume_args_index()?;

        let parsed = CallCore {
            callee: self.cache.get_term(callee_index)?,
            args: self.try_get_args(args_index, env)?,
        }
        .without_niladic_check()
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn read_and_cache_stub_assuming_term_kind_was_consumed(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.term;
        let type_index = remaining_input.consume_term_index()?;

        let parsed = StubCore {
            type_: self.cache.get_term(type_index)?,
        }
        .wrap_core(env)
        .upcast();
        self.cache.term.push(parsed);
        Ok(())
    }

    fn try_get_vcon_defs(
        &mut self,
        i: WithSourceStartIndex<VconDefsIndex>,
        env: &mut Env,
    ) -> Result<SharedVconDefs, KozoParseError> {
        if let Some(existing) = self.cache.vcon_defs.get(i.parsed.raw) {
            return Ok(existing.clone());
        }

        let missing_node_count = i.parsed.raw - self.cache.vcon_defs.len() + 1;

        for _ in 0..missing_node_count {
            self.read_and_cache_vcon_defs_assuming_dependency_terms_exist(env)?;
        }

        Ok(self.cache.vcon_defs.get(i.parsed.raw).unwrap().clone())
    }

    fn read_and_cache_vcon_defs_assuming_dependency_terms_exist(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.vcon_defs;
        let vcon_def_count = remaining_input.consume_usize()?;

        let mut out: Vec<VconDef> = Vec::with_capacity(vcon_def_count);
        for _ in 0..vcon_def_count {
            let remaining_input = &mut self.remaining_input.vcon_defs;
            let variant_name_index = remaining_input.consume_name_index()?;
            let params_index = remaining_input.consume_params_index()?;
            let selector_args_index = remaining_input.consume_args_index()?;

            out.push(VconDef {
                variant_name: self.cache.get_hard_name(variant_name_index)?,
                params: self.try_get_params(params_index, env)?,
                selector_args: self.try_get_args(selector_args_index, env)?,
            });
        }

        self.cache.vcon_defs.push(out.wrap_core(env));
        Ok(())
    }

    fn try_get_match_cases(
        &mut self,
        i: WithSourceStartIndex<MatchCasesIndex>,
        env: &mut Env,
    ) -> Result<SharedMatchCases, KozoParseError> {
        if let Some(existing) = self.cache.match_cases.get(i.parsed.raw) {
            return Ok(existing.clone());
        }

        let missing_node_count = i.parsed.raw - self.cache.match_cases.len() + 1;

        for _ in 0..missing_node_count {
            self.read_and_cache_match_cases_assuming_dependency_terms_exist(env)?;
        }

        Ok(self.cache.match_cases.get(i.parsed.raw).unwrap().clone())
    }

    fn read_and_cache_match_cases_assuming_dependency_terms_exist(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.match_cases;
        let case_count = remaining_input.consume_usize()?;

        let mut out: Vec<MatchCase> = Vec::with_capacity(case_count);
        for _ in 0..case_count {
            let remaining_input = &mut self.remaining_input.match_cases;
            let asserted_variant_name_index = remaining_input.consume_name_index()?;
            let field_reads_index = remaining_input.consume_field_reads_index()?;
            let output_index = remaining_input.consume_term_index()?;

            out.push(MatchCase {
                asserted_variant_name: self.cache.get_hard_name(asserted_variant_name_index)?,
                field_reads: self.cache.get_field_reads(field_reads_index)?,
                output: self.cache.get_term(output_index)?,
            });
        }

        self.cache.match_cases.push(out.wrap_core(env));
        Ok(())
    }

    fn try_get_params(
        &mut self,
        i: WithSourceStartIndex<ParamsIndex>,
        env: &mut Env,
    ) -> Result<SharedParams, KozoParseError> {
        if let Some(existing) = self.cache.params.get(i.parsed.raw) {
            return Ok(existing.clone());
        }

        let missing_node_count = i.parsed.raw - self.cache.params.len() + 1;

        for _ in 0..missing_node_count {
            self.read_and_cache_params_assuming_dependency_terms_exist(env)?;
        }

        Ok(self.cache.params.get(i.parsed.raw).unwrap().clone())
    }

    fn read_and_cache_params_assuming_dependency_terms_exist(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.params;
        let param_count = remaining_input.consume_usize()?;

        let mut out: Vec<Param> = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            let remaining_input = &mut self.remaining_input.params;
            let label_index = remaining_input.consume_name_index()?;
            let name_index = remaining_input.consume_name_index()?;
            let type_index = remaining_input.consume_term_index()?;

            out.push(Param {
                label: self.cache.get_hard_name(label_index)?,
                name: self.cache.get_soft_name(name_index)?,
                type_: self.cache.get_term(type_index)?,
            });
        }

        self.cache.params.push(out.wrap_core(env));
        Ok(())
    }

    fn try_get_args(
        &mut self,
        i: WithSourceStartIndex<ArgsIndex>,
        env: &mut Env,
    ) -> Result<SharedArgs, KozoParseError> {
        if let Some(existing) = self.cache.args.get(i.parsed.raw) {
            return Ok(existing.clone());
        }

        let missing_node_count = i.parsed.raw - self.cache.args.len() + 1;

        for _ in 0..missing_node_count {
            self.read_and_cache_args_assuming_dependency_terms_exist(env)?;
        }

        Ok(self.cache.args.get(i.parsed.raw).unwrap().clone())
    }

    fn read_and_cache_args_assuming_dependency_terms_exist(
        &mut self,
        env: &mut Env,
    ) -> Result<(), KozoParseError> {
        let remaining_input = &mut self.remaining_input.args;
        let arg_count = remaining_input.consume_usize()?;

        let mut out: Vec<Arg> = Vec::with_capacity(arg_count);
        for _ in 0..arg_count {
            let remaining_input = &mut self.remaining_input.args;
            let asserted_label_index = remaining_input.consume_name_index()?;
            let value_index = remaining_input.consume_term_index()?;

            out.push(Arg {
                asserted_label: self.cache.get_hard_name(asserted_label_index)?,
                value: self.cache.get_term(value_index)?,
            });
        }

        self.cache.args.push(out.wrap_core(env));
        Ok(())
    }
}

impl<'a> InputSection<'a> {
    fn current_index(&self) -> GlobalIndex {
        GlobalIndex::new(self.end_index.raw - self.remaining_input.len())
    }

    fn is_empty(&self) -> bool {
        self.remaining_input.is_empty()
    }

    fn unexpected_end_of_section_error(&self) -> UnexpectedEndOfSectionError {
        UnexpectedEndOfSectionError {
            end_index: self.end_index,
            section_id: self.section_id,
        }
    }

    fn assert_not_empty(&self) -> Result<(), KozoParseError> {
        if self.remaining_input.is_empty() {
            return Err(self.unexpected_end_of_section_error().into());
        }

        Ok(())
    }

    fn assert_empty(&self) -> Result<(), KozoParseError> {
        if !self.remaining_input.is_empty() {
            return Err(UnexpectedExtraBytesError {
                extra_bytes: self.remaining_input.to_vec(),
                extra_bytes_start_index: self.current_index(),
                section_id: self.section_id,
            }
            .into());
        }

        Ok(())
    }

    fn consume_exact_sequence<I>(&mut self, expected: I) -> Result<(), KozoParseError>
    where
        I: IntoIterator<Item = u8>,
    {
        for expected in expected {
            self.consume_exact(expected)?;
        }

        Ok(())
    }

    fn consume_exact(&mut self, expected: u8) -> Result<(), KozoParseError> {
        self.assert_not_empty()?;

        let i = self.current_index();
        let actual = self.remaining_input[0];
        self.remaining_input = &self.remaining_input[1..];

        if expected != actual {
            return Err(InvalidByteError { byte_index: i }.into());
        }

        Ok(())
    }

    fn consume_bool(&mut self) -> Result<bool, KozoParseError> {
        self.assert_not_empty()?;

        let i = self.current_index();
        let n = self.remaining_input[0];
        self.remaining_input = &self.remaining_input[1..];

        let b = match n {
            0 => false,
            1 => true,
            _ => return Err(InvalidByteError { byte_index: i }.into()),
        };

        Ok(b)
    }

    fn consume_term_kind(&mut self) -> Result<TermKind, KozoParseError> {
        self.assert_not_empty()?;

        let i = self.current_index();
        let n = self.remaining_input[0];
        self.remaining_input = &self.remaining_input[1..];

        let Some(k) = TermKind::from_u8(n) else {
            return Err(InvalidByteError { byte_index: i }.into());
        };

        Ok(k)
    }

    fn consume_usize(&mut self) -> Result<usize, KozoParseError> {
        let start_index = self.current_index();
        let n = self.consume_u64()?;
        let Ok(n) = usize::try_from(n) else {
            return Err(UsizeTooSmallError {
                attempted_convertee: n,
                usize_max: usize::MAX.try_into().unwrap(),
                byte_index: start_index,
            }
            .into());
        };

        Ok(n)
    }

    fn consume_u64(&mut self) -> Result<u64, KozoParseError> {
        let start_index = self.current_index();

        match read_uleb128(self.remaining_input.iter().copied()) {
            Ok((value, len)) => {
                self.remaining_input = &self.remaining_input[len..];
                Ok(value)
            }

            Err(Some(local_invalid_byte_index)) => Err(InvalidByteError {
                byte_index: start_index.offset(local_invalid_byte_index),
            }
            .into()),

            Err(None) => Err(self.unexpected_end_of_section_error().into()),
        }
    }

    fn consume_optional_usize(&mut self) -> Result<Option<usize>, KozoParseError> {
        let n = self.consume_usize()?;
        Ok(n.checked_sub(1))
    }

    fn consume_subsection_of_len(
        &mut self,
        len: usize,
        section_id: SectionId,
    ) -> Result<Self, KozoParseError> {
        let (slice, end_index) = self.consume_slice(len)?;
        Ok(Self {
            remaining_input: slice,
            end_index,
            section_id,
        })
    }

    fn consume_slice(&mut self, len: usize) -> Result<(&'a [u8], GlobalIndex), KozoParseError> {
        if len > self.remaining_input.len() {
            return Err(self.unexpected_end_of_section_error().into());
        }

        let slice = &self.remaining_input[..len];
        let end_index = self.current_index().offset(len);
        self.remaining_input = &self.remaining_input[len..];

        Ok((slice, end_index))
    }

    fn consume_name_index(&mut self) -> Result<WithSourceStartIndex<NameIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_field_reads_index(
        &mut self,
    ) -> Result<WithSourceStartIndex<FieldReadsIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_term_index(&mut self) -> Result<WithSourceStartIndex<TermIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_vcon_defs_index(
        &mut self,
    ) -> Result<WithSourceStartIndex<VconDefsIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_match_cases_index(
        &mut self,
    ) -> Result<WithSourceStartIndex<MatchCasesIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_params_index(
        &mut self,
    ) -> Result<WithSourceStartIndex<ParamsIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_args_index(&mut self) -> Result<WithSourceStartIndex<ArgsIndex>, KozoParseError> {
        let source_start = self.current_index();
        let raw = self.consume_usize()?;
        Ok(WithSourceStartIndex {
            parsed: TaggedIndex::new(raw),
            source_start,
        })
    }

    fn consume_universe(&mut self) -> Result<Universe, KozoParseError> {
        Ok(Universe {
            level: self.consume_usize()?,
            erasable: self.consume_bool()?,
        })
    }
}

impl KozoParserCache {
    fn get_hard_name(
        &self,
        i: WithSourceStartIndex<NameIndex>,
    ) -> Result<HardName, KozoParseError> {
        Ok(HardName {
            raw: self.get_name(i)?.clone(),
        })
    }

    fn get_soft_name(
        &self,
        i: WithSourceStartIndex<NameIndex>,
    ) -> Result<SoftName, KozoParseError> {
        Ok(SoftName {
            raw: self.get_name(i)?.clone(),
        })
    }

    fn get_name(&self, i: WithSourceStartIndex<NameIndex>) -> Result<SharedName, KozoParseError> {
        let cache = &self.name;

        let Some(value) = cache.get(i.parsed.raw) else {
            return Err(BadNameIndexError { name_index: i }.into());
        };

        Ok(value.clone())
    }

    fn get_field_reads(
        &self,
        i: WithSourceStartIndex<FieldReadsIndex>,
    ) -> Result<SharedFieldReads, KozoParseError> {
        let cache = &self.field_reads;

        let Some(value) = cache.get(i.parsed.raw) else {
            return Err(BadFieldReadsIndexError {
                field_reads_index: i,
            }
            .into());
        };

        Ok(value.clone())
    }

    fn get_term(&self, i: WithSourceStartIndex<TermIndex>) -> Result<Term, KozoParseError> {
        let cache = &self.term;

        let Some(value) = cache.get(i.parsed.raw) else {
            return Err(BadTermIndexError { term_index: i }.into());
        };

        Ok(value.clone())
    }
}
