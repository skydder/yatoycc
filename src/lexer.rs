use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Debug, PartialEq)]
pub struct Location {
    begin: u32,
    end: u32,
}

impl Location {
    pub fn new(begin: u32, end: u32) -> Self {
        Self { begin, end }
    }
}

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    NumberLiteral,
    Error,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    kind: TokenKind,
    location: Location,
}

impl Token {
    pub fn new(kind: TokenKind, location: Location) -> Self {
        Self { kind, location }
    }
}

pub struct Lexer<'code> {
    source: &'code str,
    chars: Peekable<CharIndices<'code>>,
}

impl<'code> Lexer<'code> {
    pub fn new(source: &'code str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
        }
    }

    fn skip_whitespace(&mut self) {
        // I hate "while"
        while let Some(&(_, c)) = self.chars.peek() {
            if c.is_whitespace() {
                self.chars.next();
            } else {
                break;
            }
        }
    }

    fn lex_number_literal(&mut self, start: u32, first_char: char) -> Token {
        // I hate "while"
        let mut end = start + first_char.len_utf8() as u32;

        while let Some(&(offset, next_c)) = self.chars.peek() {
            if next_c.is_ascii_digit() {
                end = offset as u32 + next_c.len_utf8() as u32;
                self.chars.next();
            } else {
                break;
            }
        }

        return Token::new(TokenKind::NumberLiteral, Location::new(start, end));
    }
}

impl<'code> Iterator for Lexer<'code> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_whitespace();

        let (start_offset, c) = self.chars.next()?;
        let start = start_offset as u32;

        if c.is_ascii_digit() {
            return Some(self.lex_number_literal(start, c));
        }

        let end = start + c.len_utf8() as u32;

        Some(Token::new(TokenKind::Error, Location::new(start, end)))
    }
}
