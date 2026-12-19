#![allow(unused)]
#![warn(rust_2018_idioms)]
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

struct Wrapper<'a> {
    items: &'a [i32],
}
// lifetime 'a wraps Wrapper to the lifetime of items

fn a(w: Wrapper<'_>) -> &i32 {
    &w.items[0]
}
fn b<'x, 'y>(w: &'x Wrapper<'y>) -> &'y i32 {
    &w.items[0]
}
fn bb<'y>(w: &Wrapper<'y>) -> &'y i32 {
    &w.items[0]
}
fn c(w: &Wrapper<'_>) -> usize {
    0
}

impl Wrapper<'_> {
    // fn d<'b,'c>(&'b self, label: &'c str) -> &'c str { label }
    fn dd<'b>(&self, label: &'b str) -> &'b str {
        label
    }
}

impl Wrapper<'_> {
    fn d<'b, 'c: 'b>(&'b self, label: &'c str) -> &'b str {
        label
    }
}

struct Named<'a> {
    name: &'a str,
}

impl<'n> Named<'n> {
    fn d(&self, label: &'n str) -> &'n str {
        if label.is_empty() { self.name } else { label }
    }
}

impl<'b> Wrapper<'b> {
    fn e(&self) -> &'b [i32] {
        self.items
    }
}

#[test]
fn test_3() {
    let data = String::from("someone");
    let outer;
    {
        let named = Named { name: &data };
        assert_eq!(named.d(""), "someone");
        assert_eq!(named.d("somebody else"), "somebody else");
        outer = named.d("");
    }
    assert_eq!(outer, "someone");
}

#[test]
fn test_4() {
    let data = [1, 2, 3];
    let e_result;
    {
        let wrapper = Wrapper { items: &data[..] };
        e_result = wrapper.e();
    }
    assert_eq!(e_result[0], data[0]);
}

struct Envelope<'a> {
    item: &'a str,
}

impl<'a> Envelope<'a> {
    fn a(&self) -> &'a str {
        self.item
    }
}

#[test]
fn envelope_test() {
    let item = String::from("hello");
    let e1 = Envelope { item: &item };
    assert_eq!(e1.a(), item.as_str());

    let aofe;
    {
        let e2 = Envelope { item: &item };
        aofe = e2.a();
    }
    assert_eq!(aofe, item.as_str());
}

struct Many<'a, 'b> {
    a: &'a str,
    b: &'b i32,
}

impl Many<'_, '_> {
    fn fa(&self) -> &str {
        self.a
    }
    fn fb(&self) -> &i32 {
        self.b
    }
    fn fc(&self, cond: bool) -> &str {
        if cond { self.a } else { "nope" }
    }
}

#[test]
fn many_test() {
    let fa;
    let fb;
    let fc;
    {
        let m1 = Many { a: "hello", b: &42 };
        fa = m1.fa();
        fb = m1.fb();
        fc = m1.fc(false);
        assert_eq!(fa, "hello");
        assert_eq!(fb, &42);
        assert_eq!(fc, "nope");
    }
    // assert_eq!(fa, "hello");
}
