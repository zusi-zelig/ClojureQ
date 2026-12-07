use crate::lexer::Token;
use chumsky::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    List(Vec<Expr>),
    Vector(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Ident(String),
    String(String),
    Number(f64),
    Keyword(String),
    Bool(bool),
    Nil,
}

pub fn parser<'a, I>() -> impl Parser<'a, I, Expr, chumsky::extra::Err<Rich<'a, Token>>>
where
    I: chumsky::input::ValueInput<'a, Token = Token, Span = SimpleSpan>,
{
    recursive(|expr| {
        let list = expr
            .clone()
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen))
            .map(Expr::List);

        let vector = expr
            .clone()
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(Expr::Vector);

        let map = expr
            .clone()
            .then(expr.clone())
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBrace), just(Token::RBrace))
            .map(Expr::Map);

        let atom = select! {
            Token::Ident(s) => Expr::Ident(s),
            Token::String(s) => Expr::String(s),
            Token::Number(s) => Expr::Number(s.parse::<f64>().unwrap()),
            Token::Keyword(s) => Expr::Keyword(s),
            Token::Bool(b) => Expr::Bool(b),
            Token::Nil => Expr::Nil,
        };

        choice((list, vector, map, atom))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer;

    fn parse(input: &str) -> Expr {
        let tokens = lexer().parse(input).into_result().unwrap();
        parser().parse(tokens.as_slice()).into_result().unwrap()
    }

    #[test]
    fn test_parser_atoms() {
        assert_eq!(parse("123"), Expr::Number(123.0));
        assert_eq!(parse("\"hello\""), Expr::String("hello".to_string()));
        assert_eq!(parse("true"), Expr::Bool(true));
        assert_eq!(parse("false"), Expr::Bool(false));
        assert_eq!(parse("nil"), Expr::Nil);
        assert_eq!(parse(":key"), Expr::Keyword("key".to_string()));
        assert_eq!(parse("my-var"), Expr::Ident("my-var".to_string()));
    }

    #[test]
    fn test_parser_list() {
        assert_eq!(
            parse("(+ 1 2)"),
            Expr::List(vec![
                Expr::Ident("+".to_string()),
                Expr::Number(1.0),
                Expr::Number(2.0),
            ])
        );
    }

    #[test]
    fn test_parser_nested() {
        assert_eq!(
            parse("(defn foo [x] (+ x 1))"),
            Expr::List(vec![
                Expr::Ident("defn".to_string()),
                Expr::Ident("foo".to_string()),
                Expr::Vector(vec![Expr::Ident("x".to_string())]),
                Expr::List(vec![
                    Expr::Ident("+".to_string()),
                    Expr::Ident("x".to_string()),
                    Expr::Number(1.0),
                ]),
            ])
        );
    }
}
