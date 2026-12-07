mod lexer;

use lexer::Lexer;

fn main() {
    let source = "#HAI
        #HEY
        Hello World!
        #KBYE";

    let mut lexer = Lexer::new(source);

    let tokens = lexer.tokenize();

    for token in tokens {
        println!("{}", token);
    }
}