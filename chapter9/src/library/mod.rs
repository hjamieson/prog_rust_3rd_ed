#![allow(unused)]
use std::fmt::Display;
use std::string::ToString;

pub struct Book {
    pub title: String,
    pub authors: Vec<String>,
    pub pages: u32,
}

impl Book {
    pub fn new(title: &str, authors: &[&str], pages: u32) -> Book {
        Book {
            title: title.to_string(),
            authors: authors
                .iter()
                .map(std::string::ToString::to_string)
                .collect(),
            pages,
        }
    }
}

impl Display for Book {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} -by- {:?} {} pages",
            self.title, self.authors, self.pages
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn book_test() {
        let b = Book {
            title: String::from("The Martian"),
            authors: vec!["Andy Weir".to_string()],
            pages: 500,
        };
        assert_eq!(b.pages, 500);

        let bb = Book::new("The Firm", &["John Grisham"], 456);
        println!("{bb}");
        assert_eq!(bb.pages, 456);
    }

    #[test]
    fn book_from_book() {
        let original = Book::new("The Stand", &["Stephen King"], 403);
        let copy = Book {
            title: String::from("Silver Bullet"),
            authors: original.authors.iter().map(String::from).collect(),
            ..original
        };
        assert_eq!(copy.pages, 403);
        assert_eq!(copy.authors[0], "Stephen King");
        assert_eq!(copy.authors[0], original.authors[0]);
    }
}

pub mod location;