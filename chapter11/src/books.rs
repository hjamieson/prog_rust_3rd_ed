#![allow(unused)]

#[cfg(test)]

mod tests {

    use serde::{Deserialize, Serialize};

    pub trait Pageable {
        fn pages(&self) -> u32;
        fn authors(&self) -> Vec<String>;
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct Book {
        title: String,
        pages: u32,
        authors: Vec<String>,
    }

    impl Pageable for Book {
        fn pages(&self) -> u32 {
            self.pages
        }

        fn authors(&self) -> Vec<String> {
            self.authors.clone()
        }
    }

    #[derive(Debug)]
    pub struct Magazine {
        title: String,
        articles: Vec<Article>,
    }

    #[derive(Debug)]
    pub struct Article {
        title: String,
        author: String,
        pg_cnt: u32,
    }

    impl Pageable for Article {
        fn pages(&self) -> u32 {
            self.pg_cnt
        }

        fn authors(&self) -> Vec<String> {
            vec![self.author.to_string()]
        }
    }

    impl Pageable for Magazine {
        fn pages(&self) -> u32 {
            self.articles.iter().map(|a| a.pg_cnt).sum()
        }

        fn authors(&self) -> Vec<String> {
            self.articles.iter().map(|a| a.author.to_string()).collect()
        }
    }

    fn show_pages<P: Pageable>(p: &P) -> u32 {
        p.pages()
    }

    fn authors<T: Pageable>(p: &T) -> Vec<String> {
        p.authors()
    }

    #[test]
    fn books_new_mag() {
        let mag = Magazine {
            title: String::from("Nature"),
            articles: vec![
                Article {
                    title: "The Larch".to_string(),
                    author: "Joe Blow".to_string(),
                    pg_cnt: 2,
                },
                Article {
                    title: "Free Pigs".to_string(),
                    author: "Miss Piggy".to_string(),
                    pg_cnt: 4,
                },
            ],
        };

        assert_eq!(mag.pages(), 6);
        assert_eq!(show_pages(&mag), 6);
    }

    #[test]
    fn authors_test() {
        let mag = Magazine {
            title: String::from("Nature"),
            articles: vec![
                Article {
                    title: "The Larch".to_string(),
                    author: "Joe Blow".to_string(),
                    pg_cnt: 2,
                },
                Article {
                    title: "Free Pigs".to_string(),
                    author: "Miss Piggy".to_string(),
                    pg_cnt: 4,
                },
            ],
        };

        let wsj = Article {
            title: String::from("Insurance Sucks"),
            author: "Bubba".to_string(),
            pg_cnt: 3,
        };

        assert_eq!(authors(&wsj), vec!["Bubba"]);
        assert_eq!(authors(&mag), vec!["Joe Blow", "Miss Piggy"]);
    }

    #[test]
    fn book_to_json() {
        let book = Book {
            title: "The Wall".to_string(),
            authors: vec!["Billy".to_string()],
            pages: 14,
        };
        assert_eq!(show_pages(&book), 14);

        let json = serde_json::to_string(&book);
        assert!(json.is_ok());
        println!("JSON: {}", json.unwrap());
    }
    #[test]
    fn book_from_json() {
        let json = r#"{
        "title": "Bluey",
        "authors":["Rusty"],
        "pages": 2}"#;

        let book_result = serde_json::from_str::<Book>(json);
        assert!(book_result.is_ok());
        let book = book_result.unwrap();
        assert_eq!(book.authors[0], "Rusty");
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Secret {
        bits: Vec<u8>,
    }

    impl Secret {
        fn show(&self) {
            let s = self
                .bits
                .iter()
                .map(|b| format!("{:08b}", b))
                .collect::<Vec<String>>()
                .join(",");
            println!("{}", s);
        }
    }

    #[test]
    fn secrets_test() {
        let pattern: [u8; 4] = [0x01, 0x02, 0x03, 0xff];
        let secret = Secret {
            bits: pattern.to_vec(),
        };
        let to_json = serde_json::to_string(&secret);
        assert!(to_json.is_ok());
        println!("secret: {}", to_json.unwrap());

        secret.show();

        let p = &secret;
        p.show();
    }
}
