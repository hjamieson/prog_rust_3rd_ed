#[test]
fn moves_test_swap() {
    let mut v = Vec::new();
    for i in 100..106 {
        v.push(i.to_string());
    }
    println!("{v:?}");
    assert!(v.len() == 6);
    assert_eq!(v[0], "100");
    assert_eq!(v.last().unwrap(), "105");

    let v101 = v.swap_remove(1);
    println!("{v:?}");
    assert_eq!(v101, "101");
    assert_eq!(v[1], "105");
    assert_eq!(v.last().unwrap(), "104");
}

#[test]
fn moves_swap_last() {
    let mut v = vec!["hello".to_string()];
    assert_eq!(v.len(), 1);
    let _removed = v.swap_remove(0);
    assert!(v.is_empty());
}
