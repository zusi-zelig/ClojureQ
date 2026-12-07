use chumsky::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Ident(String),
    String(String),
    Number(String), // Keep as string in lexer for precision, parse in AST
    Keyword(String),
    Bool(bool),
    Nil,
}

pub fn lexer<'a>() -> impl Parser<'a, &'a str, Vec<Token>, chumsky::extra::Err<Rich<'a, char>>> {
    let lparen = just('(').to(Token::LParen);
    let rparen = just(')').to(Token::RParen);
    let lbracket = just('[').to(Token::LBracket);
    let rbracket = just(']').to(Token::RBracket);
    let lbrace = just('{').to(Token::LBrace);
    let rbrace = just('}').to(Token::RBrace);

    let string = just('"')
        .ignore_then(none_of('"').repeated().collect::<String>())
        .then_ignore(just('"'))
        .map(Token::String);

    let keyword = just(':')
        .ignore_then(
            any()
                .filter(|c: &char| c.is_alphanumeric() || "-_?+*!/".contains(*c))
                .repeated()
                .at_least(1)
                .collect::<String>(),
        )
        .map(Token::Keyword);

    let ident = any()
        .filter(|c: &char| c.is_alphabetic() || "-_?+*!/=".contains(*c))
        .then(
            any()
                .filter(|c: &char| c.is_alphanumeric() || "-_?+*!/=".contains(*c))
                .repeated()
                .collect::<String>(),
        )
        .map(|(first, rest)| format!("{}{}", first, rest))
        .map(|s| match s.as_str() {
            "true" => Token::Bool(true),
            "false" => Token::Bool(false),
            "nil" => Token::Nil,
            _ => Token::Ident(s),
        });

    let number = just('-')
        .or_not()
        .map(|minus| if minus.is_some() { "-".to_string() } else { "".to_string() })
        .then(
            any()
                .filter(|c: &char| c.is_ascii_digit())
                .repeated()
                .at_least(1)
                .collect::<String>(),
        )
        .then(
            just('.')
                .ignore_then(
                    any()
                        .filter(|c: &char| c.is_ascii_digit())
                        .repeated()
                        .at_least(1)
                        .collect::<String>(),
                )
                .or_not(),
        )
        .map(|((minus, int), frac)| {
            let mut s = String::new();
            s.push_str(&minus);
            s.push_str(&int);
            if let Some(f) = frac {
                s.push('.');
                s.push_str(&f);
            }
            Token::Number(s)
        });

    let token = choice((
        lparen, rparen, lbracket, rbracket, lbrace, rbrace, string, keyword, number, ident,
    ));

    let comment = just(';')
        .ignore_then(any().filter(|c: &char| *c != '\n').repeated())
        .padded();

    token
        .padded()
        .padded_by(comment.repeated())
        .padded()
        .repeated()
        .collect::<Vec<_>>()
        .then_ignore(end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_basic() {
        let input = "(defn foo [x] (+ x 1))";
        let result = lexer().parse(input).into_result().unwrap();
        assert_eq!(
            result,
            vec![
                Token::LParen,
                Token::Ident("defn".to_string()),
                Token::Ident("foo".to_string()),
                Token::LBracket,
                Token::Ident("x".to_string()),
                Token::RBracket,
                Token::LParen,
                Token::Ident("+".to_string()),
                Token::Ident("x".to_string()),
                Token::Number("1".to_string()),
                Token::RParen,
                Token::RParen,
            ]
        );
    }

    #[test]
    fn test_lexer_types() {
        let input = r#"true false nil "hello" :key -12.3"#;
        let result = lexer().parse(input).into_result().unwrap();
        assert_eq!(
            result,
            vec![
                Token::Bool(true),
                Token::Bool(false),
                Token::Nil,
                Token::String("hello".to_string()),
                Token::Keyword("key".to_string()),
                Token::Number("-12.3".to_string()),
            ]
        );
    }
}
