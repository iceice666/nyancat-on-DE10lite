use chumsky::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub lineno: usize,
    pub labels: Vec<String>,
    pub stat: Option<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Org { addr: u32 },
    Equ { ident: String, value: i64 },
    Word { values: Vec<Operand> },
    Inst { op: String, args: Vec<Operand> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Symbol(String),
    Number(i64),
}

type Extra<'a> = extra::Err<Rich<'a, char>>;

/// Spaces and tabs only. A newline ends a line, so it is not whitespace here.
fn ws<'a>() -> impl Parser<'a, &'a str, (), Extra<'a>> + Clone {
    text::inline_whitespace()
}

fn ident<'a>() -> impl Parser<'a, &'a str, String, Extra<'a>> + Clone {
    text::ascii::ident()
        .separated_by(just('.'))
        .at_least(1)
        .to_slice()
        .map(|s: &str| s.to_string())
        .labelled("identifier")
}

/// `-12`, `42`, `0x1F`. Overflow is reported, but parsing goes on with 0.
fn number<'a>() -> impl Parser<'a, &'a str, i64, Extra<'a>> + Clone {
    let hex = just("0x")
        .or(just("0X"))
        .ignore_then(text::digits(16).at_least(1).to_slice())
        .map(|s| (s, 16));
    let bin = just("0b")
        .or(just("0B"))
        .ignore_then(text::digits(2).at_least(1).to_slice())
        .map(|s| (s, 2));
    let dec = text::digits(10).at_least(1).to_slice().map(|s| (s, 10));

    just('-')
        .or_not()
        .then(choice((hex, bin, dec)))
        .validate(|(neg, (digits, radix)), e, emitter| {
            i64::from_str_radix(digits, radix)
                .ok()
                .map(|v| if neg.is_some() { -v } else { v })
                .unwrap_or_else(|| {
                    emitter.emit(Rich::custom(e.span(), "number does not fit in i64"));
                    0
                })
        })
        .labelled("number")
}

fn operand<'a>() -> impl Parser<'a, &'a str, Operand, Extra<'a>> + Clone {
    choice((number().map(Operand::Number), ident().map(Operand::Symbol))).labelled("operand")
}

fn statement<'a>() -> impl Parser<'a, &'a str, Statement, Extra<'a>> + Clone {
    // `keyword` matches a whole identifier, so `.equal` is not read as `.equ` + `al`.
    let directive = |name| {
        just('.')
            .ignore_then(text::ascii::keyword(name))
            .then_ignore(ws())
    };

    let equ = directive("equ")
        .ignore_then(ident())
        .then_ignore(just(',').padded_by(ws()))
        .then(number())
        .map(|(ident, value)| Statement::Equ { ident, value });

    let org = directive("org")
        .ignore_then(operand())
        .validate(|op, e, emitter| match op {
            Operand::Number(n) if n >= 0 => Statement::Org { addr: n as u32 },
            _ => {
                emitter.emit(Rich::custom(
                    e.span(),
                    "`.org` needs a non-negative number literal",
                ));
                Statement::Org { addr: 0 }
            }
        });

    let word = directive("word")
        .ignore_then(
            operand()
                .separated_by(just(",").padded_by(ws()))
                .at_least(1)
                .collect(),
        )
        .map(|values| Statement::Word { values });

    let inst = ident()
        .then_ignore(ws())
        .then(
            operand()
                .separated_by(just(',').padded_by(ws()))
                .collect::<Vec<_>>(),
        )
        .map(|(op, args)| Statement::Inst { op, args });

    choice((equ, org, word, inst))
}

/// Output of one source line before we know its line number.
/// `None` means: the line had a syntax error and was skipped.
type RawLine = Option<(Vec<String>, Option<Statement>)>;

fn line<'a>() -> impl Parser<'a, &'a str, RawLine, Extra<'a>> + Clone {
    let label = ident()
        .then_ignore(ws())
        .then_ignore(just(':'))
        .then_ignore(ws());

    let comment = just(';').then(none_of("\r\n").repeated()).or_not();

    // Look at (but do not eat) the end of the line.
    let end_of_line = text::newline().or(end()).rewind();

    ws().ignore_then(label.repeated().collect::<Vec<_>>())
        .then(statement().or_not())
        .then_ignore(ws())
        .then_ignore(comment)
        .then_ignore(end_of_line)
        .map(Some)
        // Error recovery: if anything on this line fails, report the error,
        // eat everything up to the newline, and give `None` for this line.
        .recover_with(via_parser(none_of("\r\n").repeated().to(None)))
}

pub fn program<'a>() -> impl Parser<'a, &'a str, Vec<Line>, Extra<'a>> {
    line()
        .separated_by(text::newline())
        .collect::<Vec<_>>()
        .then_ignore(end())
        .map(|lines| {
            lines
                .into_iter()
                .enumerate()
                .filter_map(|(i, raw)| {
                    let (labels, stat) = raw?;
                    if labels.is_empty() && stat.is_none() {
                        return None; // blank line
                    }
                    Some(Line {
                        lineno: i + 1,
                        labels,
                        stat,
                    })
                })
                .collect()
        })
}

pub fn parse(src: &str) -> (Vec<Line>, Vec<Rich<'_, char>>) {
    let (out, errs) = program().parse(src).into_output_errors();
    (out.unwrap_or_default(), errs)
}
