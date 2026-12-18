#![allow(unused)]

#[derive(Debug)]
pub struct GQue<T> {
    q: Vec<T>,
}

impl<T> GQue<T> {
    pub fn new() -> Self {
        Self { q: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.q.len()
    }

    pub fn push(&mut self, t: T) {
        self.q.push(t);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.q.pop()
    }
}

#[test]
fn gque_test_new() {
    let mut q1 = GQue::new();
    q1.push(11);
    assert_eq!(q1.len(), 1);
    assert_eq!(q1.pop().unwrap(), 11);

    let mut q2 = GQue::new();
    q2.push("hello");
    println!("{q2:?}");
    assert_eq!(q2.len(), 1);
    assert_eq!(q2.pop(), Some("hello"));

    {
        let s = "goodbye";
        q2.push(s);
    }
    println!("{q2:?}");
}

#[test]
fn gque_test_scope() {
    let mut list = Vec::new();
    {
        let my_str = "hello";
        list.push(my_str);
    }

    assert_eq!(list.pop().unwrap(), "hello");
}

#[test]
fn gque_test_scope_owned() {
    let mut list = Vec::new();
    {
        let owned = String::from("hello");
        list.push(owned);
    }

    assert_eq!(list.pop().unwrap(), "hello");
}

#[test]
fn extrema() {
    #[derive(Debug, PartialEq)]
    struct Extreme<'a> {
        min: &'a i32,
        max: &'a i32,
    }

    fn find_extreme<'a>(l: &'a [i32]) -> Extreme<'a> {
        match l.len() {
            0 => Extreme{min: &0, max: &0},
            1 => Extreme{min: &l[0], max: &l[0]},
            _ => {
                let mut min = &l[0];
                let mut max = &l[0];
                for i in 1..l.len() {
                    if l[i] < *min { min = &l[i]}
                    if l[i] > *max { max = &l[i]}
                }
                Extreme{min, max}
            }
        }
    }

    assert_eq!(find_extreme(&[]), Extreme{min: &0, max: &0});
    assert_eq!(find_extreme(&[3]), Extreme{min: &3, max: &3});
    assert_eq!(find_extreme(&[3,2,1]), Extreme{min: &1, max: &3});
}