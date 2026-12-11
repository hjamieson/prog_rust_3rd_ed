#![allow(unused)]
use std::sync::Arc;

use rand::Rng;
use rand::RngExt;

#[test]
fn test_rnd() {
    let mut rng = rand::rng();
    let mut bank = [0; 10];
    for i in 0..bank.len() {
        bank[i] = rng.random_range(0..10);
    }
    println!("{bank:?}");
    assert!(bank.iter().sum::<i32>() > 0);
}

pub fn make_ten() -> Vec<u8> {
    let mut rng = rand::rng();
    let mut bank = [0; 10];
    for i in 0..bank.len() {
        bank[i] = rng.random_range(0..10);
    }
    Vec::from(&bank)
}

pub fn make_n(n: usize) -> Vec<u8> {
    let mut rng = rand::rng();
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push(rng.random_range(0..100));
    }
    v
}