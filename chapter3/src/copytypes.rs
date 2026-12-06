#![allow(unused)]

#[derive(Copy, Clone)]
struct MyStruct {
    age: i32,
    pos: (i32, i32),
}

#[test]
fn copy_test() {
    let s1 = MyStruct {
        age: 69,
        pos: (10, 25),
    };
    assert_eq!(s1.pos.0, 10);

    let s2 = s1;
    assert_eq!(s2.pos.0, 10);

    println!("absorb = {}", absorb_copy(s1));

    assert_eq!(s1.pos.0, 10);
}

fn absorb_copy(s: MyStruct) -> bool {
    assert!(s.age == 69);
    true
}

struct HasDrop {
    name: String,
}

impl Drop for HasDrop {
    fn drop(&mut self) {
        println!("{} has been dropped!", self.name);
    }
}

#[test]
fn rc_test() {
    use std::rc::Rc;
    let rc1 = Rc::new(HasDrop {
        name: "get over yourself".to_string(),
    });
    let rc2 = rc1.clone();
    let rc3 = rc1.clone();
    println!("found {} words", rc1.name.split_whitespace().count());
    println!("found {} words", rc2.name.split_whitespace().count());
    println!("found {} words", rc3.name.split_whitespace().count());
}
