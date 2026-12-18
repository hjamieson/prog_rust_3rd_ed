#![allow(unused)]
struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser{input}
    }

    fn rest(&self) -> &'a str {
        self.input
    }
}

#[test]
fn parser_test() {
    let input = "one two three";
    let parser = Parser::new(input);
    assert_eq!(parser.rest(),"one two three");
}

#[test]
fn parser_test_elision() {
    let input = "hello";
    let rest;
    {
        let parser = Parser::new(input);
        rest = parser.rest();
    }
    assert_eq!(rest, input);
}