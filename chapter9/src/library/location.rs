use super::Book;

pub struct Location(pub char, pub u8);

pub struct Holding(pub Book, pub Location);

#[test]
fn holding_test() {
    let book = Book::new("Zardoz",&["Sean Connery"], 212);
    let loc = Location('A', 120);
    let holding = Holding(book, loc);
    assert_eq!(holding.1.0, 'A');
}