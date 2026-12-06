#![allow(unused)]

use std::collections::HashMap;

type Table = HashMap<String, Vec<String>>;

fn show(table: &Table) {
    for (artist, works) in table {
        println!("works by artist {}:", artist);
        for work in works {
            println!("\t{work}");
        }
    }
}

fn sort(table: &mut Table) {
    for (_artist, works) in table {
        works.sort();
    }
}

#[test]
fn refs_test_show() {
    let mut table = Table::new();
    table.insert(
        "Gesualdo".to_string(),
        vec![
            "many madrigals".to_string(),
            "Tenebrae Respondia".to_string(),
        ],
    );
    table.insert(
        "Caravaggio".to_string(),
        vec![
            "The Musicians".to_string(),
            "The Calling of St. Matthew".to_string(),
        ],
    );
    table.insert(
        "Cellini".to_string(),
        vec![
            "Perseus with the head of Medusa".to_string(),
            "a salt cellar".to_string(),
        ],
    );

    show(&table);
    sort(&mut table);
    show(&table);
}

#[test]
fn refs_mut_ref() {
    let r = (1..6 + 1);
    println!("r = {:?}", r);
    println!("{}", r.product::<i32>());
    println!("{}", factorial(6));
    let f6 = &factorial(6);
    assert_eq!(f6 + &1, 721);
}

fn factorial(n: usize) -> usize {
    (1..n + 1).product()
}

#[test]
fn refs_mut_slice() {
    let mut s = vec![1, 2, 3, 4];
    let ms = &mut s[..];
    ms[1] += 5;
    assert_eq!(s[1], 7);

    let mut z = [1, 2, 3, 4];
    let mz = &mut z[..];
    mz[3] *= 5;
    assert_eq!(z[3], 20);

    let mut o = vec!["one".to_string(), "two".to_string()];
    let mo = &mut o[..];
    mo[1] = "three".to_string();
    assert_eq!(&o[1], "three");
    assert_eq!(o[1], "three");
    assert!(o[1] == "three");

    let mut j = vec![9, 7, 3, 0, 1, 4, 6, 9];
    &j[1..8].sort();
    println!("{:?}", j);
    assert_eq!(j[1], 0);
}
