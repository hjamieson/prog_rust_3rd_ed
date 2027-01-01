#![allow(unused)]
fn count<I: Iterator>(it: I) -> usize {
    let mut cnt = 0;
    for _ in it {
        cnt += 1;
    }
    cnt
}

fn copy_to_vec<I: Iterator>(it: I) -> Vec<I::Item> {
    let mut v = vec![];
    for value in it {
        v.push(value);
    }
    v
}

fn dump<I: Iterator>(it: I)
where
    <I as Iterator>::Item: std::fmt::Display,
{
    for value in it {
        println!("{}", value);
    }
}

#[test]
fn dump_test_1() {
    let v1 = vec!["one", "two", "three"];
    assert_eq!(count(v1.iter()), 3);
}

#[test]
fn dump_test_2() {
    let v1 = vec!["one", "two", "three"];
    let result = copy_to_vec(v1.iter());
    let v2 = vec![1, 2, 3];
    let v2_dump = copy_to_vec(v2.iter());

    let v2_into = copy_to_vec(v2.into_iter());
    let v1_into = copy_to_vec(v1.into_iter());

    assert_eq!(vec![1, 2, 3], v2_into);
    assert_eq!(vec!["one", "two", "three"], v1_into);
}

#[test]
fn test_iter_mapped() {
    let v1 = vec!["one", "two", "three"];
    let v1_mapped = copy_to_vec(v1.iter().map(|v| *v));
    assert_eq!(v1, v1_mapped);
}

#[test]
fn test_iter_copied() {
    let v1 = vec!["one", "two", "three"];
    let v1_copied = copy_to_vec(v1.iter().copied());
    assert_eq!(v1, v1_copied);
}

fn copy_to_vec_with_copy<'a, I, T>(it: I) -> Vec<T>
where
    I: Iterator<Item = &'a T>,
    T: Copy + 'a,
{
    let mut v = vec![];
    for value in it.copied() {
        v.push(value);
    }
    v
}

#[test]
fn test_copy_with_copy() {
    let v1 = vec!["one", "two", "three"];
    let v1_copied = copy_to_vec_with_copy(v1.iter());
    assert_eq!(v1, v1_copied);
}
