use super::*;

fn lex(source: &str) -> Vec<Spanned> {
    Lexer::new(source)
        .tokenize()
        .unwrap_or_else(|e| panic!("expected {source:?} to tokenize, got error: {e}"))
}

fn lex_err(source: &str) -> LexError {
    match Lexer::new(source).tokenize() {
        Ok(tokens) => panic!("expected {source:?} to fail to tokenize, got: {tokens:?}"),
        Err(e) => e,
    }
}

fn assert_tokens(source: &str, expected: &[(TokenType, usize)]) {
    let expected: Vec<Spanned> = expected
        .iter()
        .map(|(token, line)| Spanned {
            token: token.clone(),
            line: *line,
        })
        .collect();

    let result = lex(source);
    println!("result: {:?}", result);

    assert_eq!(result, expected, "\nsource: {source:?}");
}

fn run_cases(cases: &[(&str, &[(TokenType, usize)])]) {
    println!("run cases!");

    for (source, expected) in cases {
        println!("\n\n=====================\n\n");
        println!("source: '{}'", source);
        println!("expected: '{:?}'", expected);
        assert_tokens(source, expected);

        println!("PASSED");
        println!("\n\n=====================\n\n");
    }
}

#[test]
fn punctuation_and_comments() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        ("", &[(Eof, 1)]),
        ("();", &[(LParen, 1), (RParen, 1), (Semicolon, 1), (Eof, 1)]),
        (
            "( , ) [ ] { } . ;",
            &[
                (LParen, 1),
                (Comma, 1),
                (RParen, 1),
                (LBracket, 1),
                (RBracket, 1),
                (LBrace, 1),
                (RBrace, 1),
                (Dot, 1),
                (Semicolon, 1),
                (Eof, 1),
            ],
        ),
        (
            "// header\n(,);",
            &[
                (LParen, 2),
                (Comma, 2),
                (RParen, 2),
                (Semicolon, 2),
                (Eof, 2),
            ],
        ),
        (
            "(\n  ,\n)",
            &[(LParen, 1), (Comma, 2), (RParen, 3), (Eof, 3)],
        ),
        (
            "();  // trailing comment, no newline at all after it",
            &[(LParen, 1), (RParen, 1), (Semicolon, 1), (Eof, 1)],
        ),
        ("()", &[(LParen, 1), (RParen, 1), (Eof, 1)]),
    ];

    run_cases(cases);
}

#[test]
fn numbers() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        ("0", &[(Number(0.0), 1), (Eof, 1)]),
        ("42", &[(Number(42.0), 1), (Eof, 1)]),
        ("3.14", &[(Number(3.14), 1), (Eof, 1)]),
        ("10.5", &[(Number(10.5), 1), (Eof, 1)]),
        // a trailing dot with no digit after it is NOT part of the number
        ("2.", &[(Number(2.0), 1), (Dot, 1), (Eof, 1)]),
        (
            "1;2",
            &[(Number(1.0), 1), (Semicolon, 1), (Number(2.0), 1), (Eof, 1)],
        ),
        (
            "(1, 2.5)",
            &[
                (LParen, 1),
                (Number(1.0), 1),
                (Comma, 1),
                (Number(2.5), 1),
                (RParen, 1),
                (Eof, 1),
            ],
        ),
        // line tracking still has to work when a number follows a comment
        ("// x\n7", &[(Number(7.0), 2), (Eof, 2)]),
    ];

    run_cases(cases);
}

#[test]
fn identifiers_and_keywords() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        ("let", &[(Let, 1), (Eof, 1)]),
        ("const", &[(Const, 1), (Eof, 1)]),
        ("mut", &[(Mut, 1), (Eof, 1)]),
        ("function", &[(Function, 1), (Eof, 1)]),
        ("return", &[(Return, 1), (Eof, 1)]),
        ("class", &[(Class, 1), (Eof, 1)]),
        ("pub", &[(Pub, 1), (Eof, 1)]),
        ("init", &[(Init, 1), (Eof, 1)]),
        ("self", &[(SelfKw, 1), (Eof, 1)]),
        ("static", &[(Static, 1), (Eof, 1)]),
        ("get", &[(Get, 1), (Eof, 1)]),
        ("new", &[(New, 1), (Eof, 1)]),
        ("enum", &[(Enum, 1), (Eof, 1)]),
        ("match", &[(Match, 1), (Eof, 1)]),
        ("if", &[(If, 1), (Eof, 1)]),
        ("else", &[(Else, 1), (Eof, 1)]),
        ("while", &[(While, 1), (Eof, 1)]),
        ("for", &[(For, 1), (Eof, 1)]),
        ("typeof", &[(Typeof, 1), (Eof, 1)]),
        ("void", &[(Void, 1), (Eof, 1)]),
        // true/false are literal *values*, not bare keywords - same shape as Number(f64)
        ("true", &[(Bool(true), 1), (Eof, 1)]),
        ("false", &[(Bool(false), 1), (Eof, 1)]),
        ("x", &[(Ident("x".to_string()), 1), (Eof, 1)]),
        // maximal munch: "letter" is one identifier, NOT `Let` + `Ident("ter")`
        ("letter", &[(Ident("letter".to_string()), 1), (Eof, 1)]),
        ("x1", &[(Ident("x1".to_string()), 1), (Eof, 1)]),
        ("_foo", &[(Ident("_foo".to_string()), 1), (Eof, 1)]),
        ("if x", &[(If, 1), (Ident("x".to_string()), 1), (Eof, 1)]),
        // identifiers must stop cleanly at punctuation even with no space
        (
            "if(x)",
            &[
                (If, 1),
                (LParen, 1),
                (Ident("x".to_string()), 1),
                (RParen, 1),
                (Eof, 1),
            ],
        ),
    ];

    run_cases(cases);
}

#[test]
fn empty_char_literal_is_an_error() {
    // this one doesn't hit the missing-advance() bug below, since the loop
    // breaks out on the very first peek (the closing quote) without ever
    // needing to advance past anything
    match lex_err("''") {
        LexError::InvalidChar { .. } => {}
        other => panic!("expected InvalidCharLiteral, got {other:?}"),
    }
}

#[test]
fn char_literals() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        ("'*'", &[(Char('*'), 1), (Eof, 1)]),
        ("'\\n'", &[(Char('\n'), 1), (Eof, 1)]),
        ("'\\t'", &[(Char('\t'), 1), (Eof, 1)]),
        ("'\\''", &[(Char('\''), 1), (Eof, 1)]),
        ("'\\\\'", &[(Char('\\'), 1), (Eof, 1)]),
    ];

    run_cases(cases);

    match lex_err("'ab'") {
        LexError::InvalidChar { .. } => {}
        other => panic!("expected InvalidCharLiteral, got {other:?}"),
    }

    match lex_err("'\nx'") {
        LexError::UnterminatedChar { .. } => {}
        other => panic!("expected UnterminatedChar, got {other:?}"),
    }

    // running out of input entirely (no closing quote at all) is a second,
    // distinct way to be unterminated - not just hitting a raw '\n' early
    match lex_err("'a") {
        LexError::UnterminatedChar { .. } => {}
        other => panic!("expected UnterminatedChar, got {other:?}"),
    }

    match lex_err("'ab") {
        LexError::UnterminatedChar { .. } => {}
        other => panic!("expected UnterminatedChar, got {other:?}"),
    }

    match lex_err("'\\q'") {
        LexError::InvalidChar { message, .. } => {
            assert_eq!(message, "Invalid escape sequence '\\q'");
        }
        other => panic!("expected InvalidCharLiteral, got {other:?}"),
    }
}

#[test]
fn strings() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        ("\"\"", &[(StringVal("".to_string()), 1), (Eof, 1)]),
        ("\"hi\"", &[(StringVal("hi".to_string()), 1), (Eof, 1)]),
        (
            "\"hello world\"",
            &[(StringVal("hello world".to_string()), 1), (Eof, 1)],
        ),
        // escapes get decoded, same set as char literals
        (
            "\"line1\\nline2\"",
            &[(StringVal("line1\nline2".to_string()), 1), (Eof, 1)],
        ),
        (
            "\"tab\\there\"",
            &[(StringVal("tab\there".to_string()), 1), (Eof, 1)],
        ),
        (
            "\"quote: \\\"\"",
            &[(StringVal("quote: \"".to_string()), 1), (Eof, 1)],
        ),
        (
            "\"backslash: \\\\\"",
            &[(StringVal("backslash: \\".to_string()), 1), (Eof, 1)],
        ),
        // a single quote inside a double-quoted string needs no escaping
        (
            "\"it's fine\"",
            &[(StringVal("it's fine".to_string()), 1), (Eof, 1)],
        ),
        // the string must hand control back cleanly to the next token
        (
            "\"hi\";",
            &[(StringVal("hi".to_string()), 1), (Semicolon, 1), (Eof, 1)],
        ),
    ];

    run_cases(cases);

    // unlike char literals, an EMPTY string is perfectly valid - already
    // covered above by ("\"\"", ...), called out here so it's not missed:
    // don't reuse char literal's "empty is an error" check for strings.

    match lex_err("\"abc\ndef\"") {
        LexError::UnterminatedString { .. } => {}
        other => panic!("expected UnterminatedString, got {other:?}"),
    }

    // running out of input entirely (no closing quote at all) - the same
    // distinct failure mode we had to add a `has_reached_end`-style check
    // for in scan_char_literal
    match lex_err("\"abc") {
        LexError::UnterminatedString { .. } => {}
        other => panic!("expected UnterminatedString, got {other:?}"),
    }

    match lex_err("\"bad: \\q\"") {
        LexError::InvalidString { message, .. } => {
            assert_eq!(message, "Invalid escape sequence '\\q'");
        }
        other => panic!("expected InvalidString, got {other:?}"),
    }
}

#[test]
fn operators() {
    use TokenType::*;

    let cases: &[(&str, &[(TokenType, usize)])] = &[
        // each two-char operator standalone
        ("==", &[(Equality, 1), (Eof, 1)]),
        ("!=", &[(Inequality, 1), (Eof, 1)]),
        ("<=", &[(LessThanOrEqual, 1), (Eof, 1)]),
        (">=", &[(GreaterThanOrEqual, 1), (Eof, 1)]),
        ("+=", &[(PlusEqual, 1), (Eof, 1)]),
        ("-=", &[(MinusEqual, 1), (Eof, 1)]),
        ("::", &[(DoubleColon, 1), (Eof, 1)]),
        ("=>", &[(FatArrow, 1), (Eof, 1)]),
        // each new single-char operator standalone
        ("<", &[(LessThan, 1), (Eof, 1)]),
        (">", &[(GreaterThan, 1), (Eof, 1)]),
        ("!", &[(LogicalNot, 1), (Eof, 1)]),
        (":", &[(Colon, 1), (Eof, 1)]),
        ("?", &[(Question, 1), (Eof, 1)]),
        // single-char operators standalone
        ("=", &[(Assignment, 1), (Eof, 1)]),
        ("+", &[(Plus, 1), (Eof, 1)]),
        ("-", &[(Minus, 1), (Eof, 1)]),
        ("*", &[(Multiplication, 1), (Eof, 1)]),
        ("/", &[(Division, 1), (Eof, 1)]),
        ("%", &[(Modulus, 1), (Eof, 1)]),
        // remaining two- and three-char operators standalone
        ("*=", &[(MultiplicationEqual, 1), (Eof, 1)]),
        ("/=", &[(DivisionEqual, 1), (Eof, 1)]),
        ("%=", &[(ModulusEqual, 1), (Eof, 1)]),
        ("&&", &[(LogicalAnd, 1), (Eof, 1)]),
        ("||", &[(LogicalOr, 1), (Eof, 1)]),
        ("&&=", &[(LogicalAndEqual, 1), (Eof, 1)]),
        ("||=", &[(LogicalOrEqual, 1), (Eof, 1)]),
        // maximal munch: the longer operator wins, and whatever's left over
        // afterward is tokenized on its own, not swallowed or dropped
        ("===", &[(Equality, 1), (Assignment, 1), (Eof, 1)]),
        ("<==", &[(LessThanOrEqual, 1), (Assignment, 1), (Eof, 1)]),
        (">==", &[(GreaterThanOrEqual, 1), (Assignment, 1), (Eof, 1)]),
        ("!==", &[(Inequality, 1), (Assignment, 1), (Eof, 1)]),
        ("+==", &[(PlusEqual, 1), (Assignment, 1), (Eof, 1)]),
        ("-==", &[(MinusEqual, 1), (Assignment, 1), (Eof, 1)]),
        (":::", &[(DoubleColon, 1), (Colon, 1), (Eof, 1)]),
        (
            "*==",
            &[(MultiplicationEqual, 1), (Assignment, 1), (Eof, 1)],
        ),
        ("/==", &[(DivisionEqual, 1), (Assignment, 1), (Eof, 1)]),
        ("&&==", &[(LogicalAndEqual, 1), (Assignment, 1), (Eof, 1)]),
        ("||==", &[(LogicalOrEqual, 1), (Assignment, 1), (Eof, 1)]),
        ("&&&&", &[(LogicalAnd, 1), (LogicalAnd, 1), (Eof, 1)]),
        ("=>=", &[(FatArrow, 1), (Assignment, 1), (Eof, 1)]),
        (
            "!!x",
            &[
                (LogicalNot, 1),
                (LogicalNot, 1),
                (Ident("x".to_string()), 1),
                (Eof, 1),
            ],
        ),
        // a space splits a compound operator into its parts
        ("+ =", &[(Plus, 1), (Assignment, 1), (Eof, 1)]),
        // `++`/`--` are NOT operators in mosquito - just two separate tokens
        ("++", &[(Plus, 1), (Plus, 1), (Eof, 1)]),
        ("--", &[(Minus, 1), (Minus, 1), (Eof, 1)]),
        // a space between two `=` must NOT be merged into `==`
        ("= =", &[(Assignment, 1), (Assignment, 1), (Eof, 1)]),
        // realistic usage, adjacent to identifiers/numbers with no space
        (
            "i += 1;",
            &[
                (Ident("i".to_string()), 1),
                (PlusEqual, 1),
                (Number(1.0), 1),
                (Semicolon, 1),
                (Eof, 1),
            ],
        ),
        (
            "!x",
            &[(LogicalNot, 1), (Ident("x".to_string()), 1), (Eof, 1)],
        ),
        (
            "a::b",
            &[
                (Ident("a".to_string()), 1),
                (DoubleColon, 1),
                (Ident("b".to_string()), 1),
                (Eof, 1),
            ],
        ),
        (
            "a=>b",
            &[
                (Ident("a".to_string()), 1),
                (FatArrow, 1),
                (Ident("b".to_string()), 1),
                (Eof, 1),
            ],
        ),
        // straight from the spec: `age < 18 ? "minor" : "adult"`
        (
            "age < 18 ? \"minor\" : \"adult\"",
            &[
                (Ident("age".to_string()), 1),
                (LessThan, 1),
                (Number(18.0), 1),
                (Question, 1),
                (StringVal("minor".to_string()), 1),
                (Colon, 1),
                (StringVal("adult".to_string()), 1),
                (Eof, 1),
            ],
        ),
    ];

    run_cases(cases);
}

#[test]
fn error_on_unknown_operators() {
    // We don't support the bitwise OR (|) operator yet however we do support logical OR (||)
    // So a single | should be an error
    match lex_err("|") {
        LexError::UnknownOperator { .. } => {}
        other => panic!("expected UnknownOperator, got {other:?}"),
    }

    // same for a single & (only && is supported), including leftovers after a valid operator
    for src in ["&", "& &", "&&&", "|||", "a & b"] {
        match lex_err(src) {
            LexError::UnknownOperator { .. } => {}
            other => panic!("{src:?}: expected UnknownOperator, got {other:?}"),
        }
    }
}

#[test]
fn column_is_tracked_across_operators() {
    // `a == "oops`: the string literal starts at column 5
    match lex_err("a == \"oops") {
        LexError::UnterminatedString { start_idx, .. } => assert_eq!(start_idx, 5),
        other => panic!("expected UnterminatedString, got {other:?}"),
    }
}

#[test]
fn unknown_operator_position_is_line_relative() {
    // `|` is the third char on line 2, so column 2 (not absolute offset 4)
    match lex_err("x\n  |") {
        LexError::UnknownOperator {
            line, start_idx, ..
        } => {
            assert_eq!(line, 2);
            assert_eq!(start_idx, 2);
        }
        other => panic!("expected UnknownOperator, got {other:?}"),
    }
}

#[test]
fn unknown_characters_are_errors_not_panics() {
    for src in ["@", "#", "^", "x @ y"] {
        assert!(
            Lexer::new(src).tokenize().is_err(),
            "{src:?} should be a lex error"
        );
    }
}

#[test]
fn columns_are_line_relative_on_later_lines() {
    match lex_err("x\n a == \"oops") {
        LexError::UnterminatedString { line, start_idx } => {
            assert_eq!(line, 2);
            assert_eq!(start_idx, 6);
        }
        other => panic!("expected UnterminatedString, got {other:?}"),
    }

    match lex_err("x\ny\n  &&= \"oops") {
        LexError::UnterminatedString { line, start_idx } => {
            assert_eq!(line, 3);
            assert_eq!(start_idx, 6);
        }
        other => panic!("expected UnterminatedString, got {other:?}"),
    }

    match lex_err("x\n  @") {
        LexError::UnknownOperator {
            line, start_idx, ..
        } => {
            assert_eq!(line, 2);
            assert_eq!(start_idx, 2);
        }
        other => panic!("expected UnknownOperator, got {other:?}"),
    }
}
