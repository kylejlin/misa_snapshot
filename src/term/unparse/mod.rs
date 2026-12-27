use super::*;

use algorithm::{INDENT, Printer};
mod algorithm;

use WithNonPrintedDebNameContextRef as WithNames;

pub(in crate::term) trait Unparse {
    fn unparse(&self, fmt_params: &AstFmtParams) -> String;
}

impl<T: Print> Unparse for T {
    fn unparse(&self, fmt_params: &AstFmtParams) -> String {
        let mut printer = Printer::new();
        self.print(fmt_params, &mut printer);
        printer.eof()
    }
}

trait Print {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer);
}

impl Print for WithNames<'_, &Term> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let context = self.context;
        match self.without_context {
            Term::Deb(t) => t
                .core
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Universe(t) => t.core.print(fmt_params, printer),
            Term::Ind(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Vcon(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Forall(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Func(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Match(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Call(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
            Term::Stub(t) => t
                .with_non_printed_context(context)
                .print(fmt_params, printer),
        }
    }
}

impl Print for WithNames<'_, &Deb> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        (*self.without_context)
            .with_non_printed_context(self.context)
            .print(fmt_params, printer);
    }
}

impl Print for WithNames<'_, Deb> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let names = self.context;
        let deb = self.without_context;

        if let Some(name) = names.get_name(deb) {
            PrintButForbidUnderscore(&name.raw).print(fmt_params, printer);

            let needs_disambiguator = names.get_deb(name) != Some(deb);
            if needs_disambiguator {
                printer.word(format!("${}", deb.index_from_right));
            }

            return;
        }

        printer.word(format!("$${}", deb.index_from_right));
    }
}

impl Print for Universe {
    fn print(&self, _: &AstFmtParams, printer: &mut Printer) {
        let erasability = if self.erasable { "Prop" } else { "Set" };
        printer.word(erasability);

        let level = self.level;
        if level != 0 {
            printer.word(format!("{}", level))
        }
    }
}

impl Print for WithNames<'_, &SharedInd> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.abbreviate_inds && !self.without_context.hard_name.is_empty() {
            self.print_abbreviated(fmt_params, printer);
        } else {
            self.print_non_abbreviated(fmt_params, printer);
        }
    }
}

impl WithNames<'_, &SharedInd> {
    fn print_non_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        printer.cbox(INDENT);
        printer.word("ind");

        self.print_tags_if_needed(fmt_params, printer);

        printer.nbsp();

        term.hard_name.print(fmt_params, printer);

        if term.recursor_name.raw != term.hard_name.raw {
            printer.nbsp();
            term.recursor_name.print(fmt_params, printer);
        }

        let delimited_selector_params = DelimitedParams {
            params: self.selector_params(),
            delimiters: ("[", "]"),
            skip_delimiters_if_zero_params: true,
            decreasing_param_index: None,
        };
        delimited_selector_params.print(fmt_params, printer);

        printer.word(": ");
        term.universe.print(fmt_params, printer);

        printer.nbsp();

        printer.word("{");
        printer.hardbreak_if_nonempty();

        for vcon_def in self.vcon_defs() {
            vcon_def.print(fmt_params, printer);
            printer.hardbreak();
        }
        printer.offset(-INDENT);
        printer.end();
        printer.word("}");
    }

    fn print_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        assert!(!term.hard_name.is_empty());

        printer.cbox(INDENT);

        printer.word("#");

        SoftName {
            raw: term.hard_name.raw.clone(),
        }
        .print(fmt_params, printer);

        self.print_tags_if_needed(fmt_params, printer);

        printer.zerobreak();

        printer.offset(-INDENT);
        printer.end();
    }

    fn print_tags_if_needed(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.omit_ind_tags {
            return;
        }

        let delimited_args = DelimitedArgs {
            args: self.tags(),
            delimiters: ("<", ">"),
            skip_delimiters_if_zero_args: true,
        };
        delimited_args.print(fmt_params, printer);
    }
}

impl Print for WithNames<'_, &SharedVcon> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.abbreviate_vcons && !self.without_context.asserted_variant_name.is_empty() {
            self.print_abbreviated(fmt_params, printer);
        } else {
            self.print_non_abbreviated(fmt_params, printer);
        }
    }
}

impl WithNames<'_, &SharedVcon> {
    fn print_non_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        printer.word("vcon");

        printer.word("(");

        printer.cbox(INDENT);
        printer.zerobreak();

        printer.word(format!("{}", term.variant_index));
        printer.trailing_comma(false);

        term.asserted_variant_name.print(fmt_params, printer);
        printer.trailing_comma(false);

        self.type_family().print(fmt_params, printer);
        printer.trailing_comma(true);

        printer.offset(-INDENT);
        printer.end();

        printer.word(")");
    }

    fn print_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        assert!(!term.asserted_variant_name.is_empty());

        printer.cbox(INDENT);

        printer.word("#");

        SoftName {
            raw: term.asserted_variant_name.raw.clone(),
        }
        .print(fmt_params, printer);

        self.print_tags_if_needed(fmt_params, printer);

        printer.zerobreak();

        printer.offset(-INDENT);
        printer.end();
    }

    fn print_tags_if_needed(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.omit_ind_tags {
            return;
        }

        let Some(type_family) = self.type_family().as_ind() else {
            return;
        };

        let delimited_args = DelimitedArgs {
            args: type_family.tags(),
            delimiters: ("<", ">"),
            skip_delimiters_if_zero_args: true,
        };
        delimited_args.print(fmt_params, printer);
    }
}

impl Print for WithNames<'_, &SharedForall> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.cbox(INDENT);

        printer.word("For");

        let delimited_params = DelimitedParams {
            params: self.params(),
            delimiters: ("(", ")"),
            skip_delimiters_if_zero_params: true,
            decreasing_param_index: None,
        };
        delimited_params.print(fmt_params, printer);

        printer.cbox(-INDENT);
        printer.word(": ");
        self.output_type().print(fmt_params, printer);
        printer.end();
        printer.end();
    }
}

impl Print for WithNames<'_, &SharedFunc> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.abbreviate_funcs && !self.without_context.recursor_name.is_empty() {
            self.print_abbreviated(fmt_params, printer);
        } else {
            self.print_non_abbreviated(fmt_params, printer);
        }
    }
}

impl WithNames<'_, &SharedFunc> {
    fn print_non_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        printer.cbox(INDENT);

        printer.word("func");

        if !term.recursor_name.is_empty() {
            printer.nbsp();
            term.recursor_name.print(fmt_params, printer);
        }

        let delimited_params = DelimitedParams {
            params: self.params(),
            delimiters: ("(", ")"),
            skip_delimiters_if_zero_params: true,
            decreasing_param_index: self.without_context.decreasing_index,
        };
        delimited_params.print(fmt_params, printer);

        printer.cbox(-INDENT);
        self.print_output_type_clause_if_needed(fmt_params, printer);

        printer.end();

        printer.nbsp();
        printer.word("{");
        printer.hardbreak_if_nonempty();
        printer.ibox(0);

        self.output().print(fmt_params, printer);

        printer.end();
        printer.hardbreak();
        printer.offset(-INDENT);
        printer.end();
        printer.word("}");
    }

    fn print_output_type_clause_if_needed(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.omit_func_output_type_clause {
            return;
        }

        printer.word(": ");

        self.output_type().print(fmt_params, printer);
    }

    fn print_abbreviated(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        assert!(!term.recursor_name.is_empty());

        printer.word("%");

        term.recursor_name.print(fmt_params, printer);
    }
}

impl Print for WithNames<'_, &SharedMatch> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.cbox(INDENT);
        printer.word("match");
        printer.nbsp();
        printer.cbox(-INDENT);
        printer.cbox(0);
        self.matchee().print(fmt_params, printer);

        if fmt_params.omit_match_return_clause {
            printer.space();
        } else {
            printer.nbsp();
        }

        printer.end();
        printer.end();

        self.print_return_clause_if_needed(fmt_params, printer);

        self.print_cases(fmt_params, printer);

        printer.end();
    }
}

impl WithNames<'_, &SharedMatch> {
    fn print_return_clause_if_needed(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.omit_match_return_clause {
            return;
        }

        let term = self.without_context;

        printer.word("return");

        let needs_output_type_params_clause = !term.output_type_selector_field_reads.is_empty()
            || !term.output_type_matchee_param_name.is_empty();
        if needs_output_type_params_clause {
            printer.word("(");

            if !term.output_type_selector_field_reads.is_empty() {
                printer.word("[");
                printer.cbox(0);
                printer.zerobreak();

                for (i, read) in term.output_type_selector_field_reads.iter().enumerate() {
                    read.print(fmt_params, printer);

                    let is_last = i == term.output_type_selector_field_reads.len() - 1;
                    printer.trailing_comma(is_last);
                }

                printer.offset(-INDENT);
                printer.end();

                printer.word("]");
            }

            let needs_comma_in_between = !term.output_type_selector_field_reads.is_empty()
                && !term.output_type_matchee_param_name.is_empty();
            if needs_comma_in_between {
                printer.word(", ");
            }

            if !term.output_type_matchee_param_name.is_empty() {
                term.output_type_matchee_param_name
                    .print(fmt_params, printer);
            }

            printer.word(")");
        }

        printer.word(" {");
        printer.space();
        printer.ibox(0);
        self.output_type().print(fmt_params, printer);
        printer.end();
        printer.space();
        printer.offset(-INDENT);
        printer.word("}");
    }

    fn print_cases(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        if fmt_params.omit_match_return_clause {
            self.print_cases_assuming_return_clause_was_not_printed(fmt_params, printer);
        } else {
            self.print_cases_assuming_return_clause_was_printed(fmt_params, printer);
        }
    }

    fn print_cases_assuming_return_clause_was_printed(
        &self,
        fmt_params: &AstFmtParams,
        printer: &mut Printer,
    ) {
        for case in self.cases() {
            case.print(fmt_params, printer);
        }
    }

    fn print_cases_assuming_return_clause_was_not_printed(
        &self,
        fmt_params: &AstFmtParams,
        printer: &mut Printer,
    ) {
        // TODO: See if we need to insert a hardbreak here.

        for (i, case) in self.cases().into_iter().enumerate() {
            if i == 0 {
                case.print_without_leading_space(fmt_params, printer);
                continue;
            }

            case.print(fmt_params, printer);
        }
    }
}

impl Print for WithNames<'_, &SharedCall> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let term = self.without_context;

        let callee_needs_parens = term.callee.is_forall();

        if callee_needs_parens {
            printer.word("(");
        }

        self.callee().print(fmt_params, printer);

        if callee_needs_parens {
            printer.word(")");
        }

        printer.word("(");

        if term.args.len() == 1 {
            let arg = self.args().get(0).unwrap();
            arg.print(fmt_params, printer);
        } else {
            printer.cbox(INDENT);
            printer.zerobreak();
            for (i, arg) in self.args().into_iter().enumerate() {
                arg.print(fmt_params, printer);

                let is_last = i == term.args.len() - 1;
                printer.trailing_comma(is_last);
            }
            printer.offset(-INDENT);
            printer.end();
        }

        printer.word(")");
    }
}

impl Print for WithNames<'_, &SharedStub> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.word("stub");

        printer.word("(");

        self.type_().print(fmt_params, printer);

        printer.word(")");
    }
}

impl Print for WithNames<'_, &VconDef> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        self.without_context.variant_name.print(fmt_params, printer);

        printer.cbox(INDENT);

        let delimited_params = DelimitedParams {
            params: self.params(),
            delimiters: ("(", ")"),
            skip_delimiters_if_zero_params: true,
            decreasing_param_index: None,
        };
        delimited_params.print(fmt_params, printer);

        let delimited_selector_args = DelimitedArgs {
            args: self.selector_args(),
            delimiters: ("[", "]"),
            skip_delimiters_if_zero_args: true,
        };
        delimited_selector_args.print(fmt_params, printer);

        printer.end();
    }
}

impl Print for WithNames<'_, &MatchCase> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.word(" ");
        self.print_without_leading_space(fmt_params, printer);
    }
}

impl WithNames<'_, &MatchCase> {
    fn print_without_leading_space(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.word("case ");
        self.without_context
            .asserted_variant_name
            .print(fmt_params, printer);

        let field_read_count = self.without_context.field_reads.len();

        if !self.without_context.field_reads.is_empty() {
            printer.word("(");

            printer.cbox(0);
            printer.zerobreak();
            for (i, read) in self.without_context.field_reads.iter().enumerate() {
                read.print(fmt_params, printer);

                let is_last = i == field_read_count - 1;
                printer.trailing_comma(is_last);
            }
            printer.offset(-INDENT);
            printer.end();

            printer.word(")");
        }
        printer.nbsp();

        printer.word("{");
        printer.space();
        printer.ibox(0);
        self.output().print(fmt_params, printer);
        printer.end();
        printer.space();
        printer.offset(-INDENT);
        printer.word("}");
    }
}

impl Print for WithNames<'_, &Param> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let param = self.without_context;

        enum LabelAndOrName {
            Label,
            Name,
            LabelAndName,
        }

        let style = if param.label.is_empty() {
            LabelAndOrName::Name
        } else if param.label.raw == param.name.raw {
            LabelAndOrName::Label
        } else {
            LabelAndOrName::LabelAndName
        };

        match style {
            LabelAndOrName::Name => {
                param.name.print(fmt_params, printer);
            }

            LabelAndOrName::Label => {
                param.label.print(fmt_params, printer);
            }

            LabelAndOrName::LabelAndName => {
                param.label.print(fmt_params, printer);
                printer.nbsp();
                param.name.print(fmt_params, printer);
            }
        }

        printer.word(": ");

        self.type_().print(fmt_params, printer);
    }
}

impl Print for WithNames<'_, &Arg> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let asserted_label = &self.without_context.asserted_label;

        if asserted_label.is_empty() {
            self.value().print(fmt_params, printer);
            return;
        }

        asserted_label.print(fmt_params, printer);
        printer.word(": ");
        printer.ibox(0);
        self.value().print(fmt_params, printer);
        printer.end();
    }
}

impl Print for FieldRead {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let FieldRead {
            asserted_label,
            name,
        } = self;

        if !asserted_label.is_empty() && asserted_label.raw == name.raw {
            asserted_label.print(fmt_params, printer);
            return;
        }

        if !asserted_label.is_empty() {
            asserted_label.print(fmt_params, printer);
            printer.nbsp();
        }

        name.print(fmt_params, printer);
    }
}

struct DelimitedParams<'a> {
    params: WithNames<'a, &'a SharedParams>,
    delimiters: (&'static str, &'static str),
    skip_delimiters_if_zero_params: bool,
    decreasing_param_index: Option<usize>,
}

impl Print for DelimitedParams<'_> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let &DelimitedParams {
            delimiters,
            skip_delimiters_if_zero_params,
            decreasing_param_index,
            ..
        } = self;

        let params = &self.params;

        if skip_delimiters_if_zero_params && params.is_empty() {
            return;
        }

        let (left_delimiter, right_delimiter) = delimiters;

        printer.word(left_delimiter);
        printer.neverbreak();
        printer.cbox(0);
        printer.zerobreak();

        for (i, param) in params.into_iter().enumerate() {
            if decreasing_param_index == Some(i) {
                printer.word("dec ");
            }

            param.print(fmt_params, printer);

            let is_last = i == params.len() - 1;
            printer.trailing_comma(is_last);
        }

        printer.offset(-INDENT);
        printer.end();
        printer.word(right_delimiter);
    }
}

struct DelimitedArgs<'a> {
    args: WithNames<'a, &'a SharedArgs>,
    delimiters: (&'static str, &'static str),
    skip_delimiters_if_zero_args: bool,
}

impl Print for DelimitedArgs<'_> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let &DelimitedArgs {
            delimiters,
            skip_delimiters_if_zero_args,
            ..
        } = self;

        let args = &self.args;

        if skip_delimiters_if_zero_args && args.is_empty() {
            return;
        }

        let (left_delimiter, right_delimiter) = delimiters;

        printer.word(left_delimiter);
        printer.neverbreak();
        printer.cbox(0);
        printer.zerobreak();

        for (i, arg) in args.into_iter().enumerate() {
            arg.print(fmt_params, printer);

            let is_last = i == args.len() - 1;
            printer.trailing_comma(is_last);
        }

        printer.offset(-INDENT);
        printer.end();
        printer.word(right_delimiter);
    }
}

impl Print for HardName {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        printer.word("@");
        PrintButAllowUnderscore(&self.raw).print(fmt_params, printer);
    }
}

impl Print for SoftName {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        PrintButAllowUnderscore(&self.raw).print(fmt_params, printer);
    }
}

struct PrintButAllowUnderscore<'a>(&'a Name);

impl Print for PrintButAllowUnderscore<'_> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let name = self.0;

        if name.is_empty() {
            printer.word("_");
            return;
        }

        PrintButForbidUnderscore(name).print(fmt_params, printer);
    }
}

struct PrintButForbidUnderscore<'a>(&'a Name);

impl Print for PrintButForbidUnderscore<'_> {
    fn print(&self, fmt_params: &AstFmtParams, printer: &mut Printer) {
        let name = self.0;

        if name.is_non_empty_simple_name_chain() {
            printer.word(name.value.clone());
            return;
        }

        PrintAsGeneralizedName(name).print(fmt_params, printer);
    }
}

struct PrintAsGeneralizedName<'a>(&'a Name);

impl Print for PrintAsGeneralizedName<'_> {
    fn print(&self, _: &AstFmtParams, printer: &mut Printer) {
        let name = self.0;
        printer.word(name.as_generalized_name());
    }
}
