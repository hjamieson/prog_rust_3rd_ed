#![allow(unused)]

fn double(n: i32) -> i32 {
    n * 2
}

#[test]
fn express_test_if() {
    let nums = [1,2,3,4,5,6];
    let dubs: Vec<i32> = nums.iter()
        .map(|x| if *x % 2 == 0 {double(*x)} else {*x})
        .collect();
    assert_eq!(dubs[0], nums[0]);
    assert_eq!(dubs[5], 12);

    let d2: Vec<Option<i32>> = (0..6)
        .map(|n| if n % 2 == 0 {Some(n)} else {None})
        .collect();
    println!("{:?}", d2);
    assert_eq!(d2[0], Some(0));

}

#[test]
fn express_while_let() {
    let data = vec![Some(1), Some(2), Some(3), None, Some(4)];
    let mut it = data.iter();
    while let Some(Some(val)) = it.next() {
        println!("while found {val:?}");
    }
    assert_eq!(data.len(), 5);
    
}
