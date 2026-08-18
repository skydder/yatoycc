mod lexer;

use lexer::Lexer;
fn main() {
    println!("Hello, world!");
    println!("{:?}", Lexer::new(" 14123   ").next());
}
