#![allow(unused)]

use std::fmt;
fn pirates_share(total: u64, crew_size: usize) -> Result<u64, &'static str> {
    if crew_size == 0 {
        return Err("divide by zero");
    }
    let share = (total / 2) / crew_size as u64;
    Ok(share)
}

fn returns_some_num(cond: bool) -> Option<i64> {
    if cond {
        return Some(42);
    }
    None
}

fn early_return(cond: bool) -> Option<i64> {
    let v = returns_some_num(cond)?;
    Some(v * 2)
}

#[test]
fn errs_test_crew_share() {
    assert_eq!(pirates_share(50, 25), Ok(1));
    assert_eq!(pirates_share(50, 0), Err("divide by zero"));

    let div0 = pirates_share(50, 0);
    assert!(div0.is_err());
    match div0 {
        Err(m) => {
            println!("correct: {m}")
        }
        _ => println!("expected an error"),
    }
}

#[test]
fn errs_test_early_return() {
    let mut test = early_return(true);
    assert!(test.is_some());

    test = early_return(false);
    assert!(test.is_none());
}

#[test]
fn errs_test_result_ok() {
    let mut test = pirates_share(50, 25);
    match test.ok() {
        Some(val) => println!("we got {val}"),
        None => println!("we got nuthin"),
    }

    test = pirates_share(50, 0);
    match test.ok() {
        Some(val) => println!("we got {val}"),
        None => println!("we got nuthin"),
    }

    let val = pirates_share(50, 25).unwrap_or(24);
    assert_eq!(val, 1);
    let val2 = pirates_share(50, 0).unwrap_or(24);
    assert_eq!(val2, 24);
}

#[derive(Debug)]
struct ErrorA {}
impl fmt::Display for ErrorA {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error A has occurred")
    }
}
#[derive(Debug)]
struct ErrorB {}
impl fmt::Display for ErrorB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error B has occurred")
    }
}
#[derive(Debug)]
enum BooBoo {
    A(ErrorA),
    B(ErrorB),
}

impl From<ErrorA> for BooBoo {
    fn from(value: ErrorA) -> Self {
        BooBoo::A(value)
    }
}

impl From<ErrorB> for BooBoo {
    fn from(value: ErrorB) -> Self {
        BooBoo::B(value)
    }
}

fn might_be_a_or_b() -> Result<(), BooBoo> {
    try_a()?;
    try_b()?;
    Ok(())
}

fn try_a() -> Result<(), ErrorA> {
    Err(ErrorA {})
}
fn try_b() -> Result<(), ErrorB> {
    Err(ErrorB {})
}

#[test]
fn errs_booboo() {
    let o = might_be_a_or_b();
    match o {
        Ok(_) => println!("all is ok"),
        Err(BooBoo::A(a)) => println!("{a}"),
        Err(BooBoo::B(b)) => println!("{b}"),
    }
}
