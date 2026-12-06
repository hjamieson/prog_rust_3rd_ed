fn main() {
    println!("Hello, world!");
}

#[test]
fn test_split() {
    let txt = "bubba please";
    let (a, _) = txt.split_at(5);
    assert_eq!(a, "bubba")
}

#[test]
fn test_array() {
    let a1 = [1, 2, 4, 7, 11, 16];
    let a2 = ["alpha", "beta", "gamma"];
    assert_eq!(a1[3], 7);
    assert_eq!(a2[1], "beta");

    let mut a3 = [
        "tango".to_string(),
        "foxtrot".to_string(),
        "delta".to_string(),
    ];
    let aa = &a3[2];
    assert_eq!(aa, "delta");
    let bb = &mut a3[2];
    assert_eq!(bb, "delta");
    *bb = "omega".to_string();
    println!("a3 is now {:?}", a3);
    take_slice(&a3[..]);

    let a4 = [5; 6];
    println!("a4 = {a4:?}");
}

#[allow(unused)]
fn take_slice(sl: &[String]) {
    println!("sl has {} elements", sl.len());
}

mod copytypes;
mod moves;
mod refs;
mod slices;
mod vectors;
