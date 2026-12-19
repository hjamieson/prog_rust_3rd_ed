pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;
    use library::Book;
    use library::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn library_use_book() {
        let book = Book::new("Lord of the Rings", &["Tolkein"], 1092);
        assert_eq!(book.pages, 1092);
    }

    #[test]
    fn library_test_holding() {
        let book = Book::new("Lassie", &["Somebody"], 50);
        let loc = location::Location('A', 12);
        let hold = location::Holding(book, loc);
        assert_eq!(hold.1.0, 'A');
        assert_eq!(hold.0.title, "Lassie");
    }
}

mod gque;
mod implicits;
mod library;
mod parser;
mod queue;
mod int_mut;
