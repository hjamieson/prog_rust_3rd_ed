#![allow(unused)]

use rand::prelude::*;

fn is_sorted(l: &[u8]) -> bool {
    for n in 0..l.len()-1 {
        if l[n] > l[n+1] {
            return false
        }
    }
    true
}

fn sort(l: &mut [u8]) {
    for i in 0..l.len() {
        for j in 0..l.len() {
            if l[i] < l[j] {
                swap(i, j,  l);
            }
        }
    }
}

fn swap(l: usize, r: usize, deck: &mut [u8]){
    let tmp = deck[l];
    deck[l] = deck[r];
    deck[r] = tmp;
}

#[test]
fn rand_test_is_sorted() {
    assert!(is_sorted(&[1,2,3,4]));
    assert!(!is_sorted(&[5,4,3,2]));
    assert!(!is_sorted(&[1,2,3,4,1]));
}

#[test]
fn rand_test_sort() {
    let mut nums = [4,3,2,1];
    sort(&mut nums[..]);
    assert!(is_sorted(&nums));
}

#[test]
fn rand_test_rng() {
    let mut rng = rand::rng();
    let mut v: Vec<u8> = Vec::new();
    for i in 0..10 {
        v.push(rng.random_range(0..50));
    }
    assert_eq!(v.len(), 10);
    println!("{:?}", v); 
    sort(&mut v);
    println!("{:?}", v); 

}