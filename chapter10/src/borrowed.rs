#![allow(unused)]

struct Person {
    first: String,
    last: String,
}

impl Person {
    fn new(first: &str, last: &str) -> Self {
        Self {
            first: first.to_string(),
            last: last.to_string(),
        }
    }

    fn is_smith(&self) -> bool {
        match self {
            Person { first: _, last: ln } => ln == "smith",
        }
    }

    fn married(&mut self, new_last: &str) {
        self.last = new_last.to_string();
    }

    fn into_last(self) -> String {
        self.last
    }

    fn last_name(&self) -> &str {
        self.last.as_str()
    }
}

#[test]
fn borrowed_is_smith() {
    let hugh = Person::new("hugh", "smith");
    assert!(hugh.is_smith());

    //let p = Person::is_smith(hugh);
    let r = &hugh;
    //hugh.married("jones");

    let mut mut_hugh = hugh;
    mut_hugh.married("jones");
    assert!(!mut_hugh.is_smith());
}

#[test]
fn last_name_test() {
    let alex = Person::new("alex", "turd");
    assert_eq!(alex.last_name(), "turd");
    assert_eq!(Person::last_name(&alex), "turd");
}
