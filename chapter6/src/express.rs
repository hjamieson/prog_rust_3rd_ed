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

#[test]
fn express_shift_test() {
    let n: u32 = 1;
    for p in (1..=8){
        println!("{}({})", n << p, p );
    }
}

#[test]
fn express_player() {
    struct Player {
        age: u8,
        name: String,
    }
    let jose = Player{age: 21, name: "Jose".to_string()};
    let p_jose = &jose;
    assert_eq!(jose.age, p_jose.age);
    assert_eq!(jose.name, "Jose");
    assert_eq!(p_jose.name, "Jose");
    assert_eq!(&"Jose".to_string(), "Jose");
}