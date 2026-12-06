#[test]
fn test_vec_new() {
    let v1 = vec![1, 2, 7, 11];
    assert_eq!(v1.len(), 4);
}

#[test]
fn test_vec_append() {
    let mut v1 = vec![
        "now".to_string(),
        "is".to_string(),
        "the".to_string(),
        "time".to_string(),
    ];
    v1.push("lincoln".to_string());
    assert_eq!(v1.len(), 5);
    show(&v1);

    let v1a: Vec<&String> = v1.iter().collect();
    show(v1a.as_slice());

    let v2 = "now is the time for all good men"
        .split(" ")
        .map(|w| w.to_owned())
        .collect::<Vec<String>>();
    show(&v2);
}

#[test]
fn test_split_owned_string() {
    let v1: Vec<&str> = "And the rockets red glare".split_whitespace().collect();
    show(&v1[..]);

    let v2: Vec<&str> = "Once in a long while".split_whitespace().collect();
    show(v2.as_slice());
}

#[test]
fn test_vec_init() {
    let v1 = vec![12; 5];
    let s1: Vec<String> = v1.iter().map(|s| s.to_string()).collect();
    show(&s1);
}

#[allow(unused)]
pub fn show<S: AsRef<str>>(s: &[S]) {
    //    for item in s {
    //        println!("shown: {}", item.as_ref());
    //    }
    let v: Vec<&str> = s.iter().map(|w| w.as_ref()).collect();
    println!("show-v: {:?}", v);
}
