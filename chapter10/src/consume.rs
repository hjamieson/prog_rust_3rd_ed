#![allow(unused)]

#[derive(Debug)]
enum Secret {
    Unset,
    Set(String),
}

use self::Secret::*;

fn crack_code(s: &Secret) -> &str {
    match s {
        Unset => "not set",
        Set(key) => key,
    }
}

#[test]
fn consume_test_set() {
    let code = Set(String::from("abcd"));
    match code {
        Unset => println!("code not set"),
        Set(key) => println!("your key is {key}"),
    }
    // println!("{code:?}");   // code is no longer value.  match consumed the value.
}

#[test]
fn consume_test_set_2() {
    let code = Set(String::from("abcd"));
    match &code {
        Unset => println!("code not set"),
        Set(key) => println!("your key is {key}"),
    }
    println!("{code:?}"); // code is no longer value.  match consumed the value.
}

#[test]
fn comsume_crack_code() {
    let secret = Unset;
    assert_eq!(crack_code(&secret), "not set");
    assert_eq!(crack_code(&secret), "not set");
}
#[test]
fn consume_test_set_3() {
    let code = Set(String::from("abcd"));
    match code {
        Unset => println!("code not set"),
        Set(ref key) => println!("your key is {key}"),
    }
    println!("{code:?}"); // code is still valid! ref borrowed non-copy key.
}

#[derive(Debug)]
struct Account<'a> {
    id: i32,
    number: String,
    kind: &'a str,
}

impl Account<'_> {
    fn new(number: String) -> Self {
        Account {
            id: -1,
            number,
            kind: &"blank",
        }
    }
}

#[test]
fn account_test_1() {
    let a1 = Account::new(String::from("a100-nr3"));
    println!("{:?}", a1);

    match a1 {
        Account { id, ref number, .. } => println!("number is {number}"),
    }
    // println!("{:?}", a1);  // still a valid ref.
    match a1 {
        Account { kind, .. } => println!("account kind is {}", kind),
    }

    match a1 {
        Account { .. } => println!("matched on .."),
    }

    assert!(matches!(a1, Account { .. }));
    assert!(matches!(a1, Account { id, .. }));
    assert!(matches!(a1, Account { id, ref number,.. }));
}

#[test]
fn slice_test_1() {
    let sl = ["able", "baker", "charlie", "dog"];
    let result = match sl {
        [f, .., l] => (f, l),
    };
    assert_eq!(result, ("able", "dog"));
}
