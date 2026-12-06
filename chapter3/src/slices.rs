#[test]
fn new_slice() {
    let v1: Vec<String> = "king kong is big"
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let sv1: &[String] = &v1;
    println!("{sv1:?}");
    assert_eq!(sv1[0], "king");
    use crate::vectors;
    vectors::show(sv1);
    println!("{:?}", &sv1[1..2]);
}

#[allow(unused)]
pub fn add_up(s: &[i32]) -> i64 {
    let nn: i64 = s.iter().copied().map(i64::from).sum();
    nn
}

#[test]
fn addup_test() {
    let nums = vec![5; 4];
    let _nn = &nums;
    let _mm = &nums[1..3];
    assert_eq!(add_up(&nums), 20);
    assert_eq!(add_up(_nn), 20);
    assert_eq!(add_up(_mm), 10);
}

#[test]
fn addup_options() {
    let v: Vec<Option<i32>> = vec![Some(5), Some(6), None];
    let sumv: Option<i32> = v.iter().copied().sum();
    assert_eq!(sumv, None);

    let sum11: Option<i32> = vec![Some(5), Some(6)].iter().copied().sum();
    assert_eq!(sum11, Some(11));
}
