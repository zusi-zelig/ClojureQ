use chumsky::prelude::*;

fn main() {
    let comment = just::<_, _, chumsky::extra::Err<Rich<'_, char>>>(';')
        .ignore_then(any().filter(|c| *c != '\n').repeated())
        .padded();
}
