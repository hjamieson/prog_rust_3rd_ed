#![allow(unused)]

use std::cell::{Ref, RefCell};
struct Package {
    address: String,
    contents: RefCell<String>,
}

impl Package {
    fn new(address: &str, contents: &str) -> Self {
        Self {
            address: address.to_owned(),
            contents: RefCell::new(contents.to_owned()),
        }
    }

    fn adjust(&self, contents: &str) -> String {
        self.contents.replace(contents.to_owned())
    }

    fn show_contents(&self) -> Ref<'_, String> {
        self.contents.borrow()
    }
}

#[test]
fn package_test_1() {
    let p1 = Package::new("100 memory lane", "pair of socks");
    {
        let s = p1.show_contents();
        assert_eq!(s.as_str(), "pair of socks");
    }

    let old = p1.adjust("swimsuit");
    assert_eq!(p1.show_contents().as_str(), "swimsuit");
    assert_eq!(old.as_str(), "pair of socks");

    let a = p1.show_contents();
    let b = p1.show_contents();
    assert_eq!(*a, *b);
}
