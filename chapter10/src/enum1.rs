#![allow(unused)]

use std::cmp::Ordering::{self, *};

fn compare(n: i32, m: i32) -> Ordering {
    if n < m {
        Ordering::Less
    } else if m < n {
        Greater
    } else {
        Ordering::Equal
    }
}

#[test]
fn compare_test() {
    let o = compare(10, 20);
    assert_eq!(o, Less);
    assert_eq!(compare(20, 10), Greater);
    assert_eq!(compare(21, 21), Equal);
}

#[derive(Debug, PartialEq)]
enum BinaryTree<T> {
    Empty,
    NonEmpty(Box<TreeNode<T>>),
}

#[derive(Debug, PartialEq)]
struct TreeNode<T> {
    value: T,
    left: BinaryTree<T>,
    right: BinaryTree<T>,
}

use self::BinaryTree::*;

impl<T: Ord> BinaryTree<T> {
    fn add(&mut self, value: T) {
        let mut place = self;
        while let BinaryTree::NonEmpty(node) = place {
            if value <= node.value {
                place = &mut node.left;
            } else {
                place = &mut node.right;
            }
        }
        *place = BinaryTree::NonEmpty(Box::new(TreeNode {
            value,
            left: BinaryTree::Empty,
            right: BinaryTree::Empty,
        }));
    }
}

#[test]
fn bt_test_new() {
    let tree: BinaryTree<i32> = Empty;
    assert_eq!(tree, Empty);

    let tree2: BinaryTree<i32> = NonEmpty(Box::new(TreeNode {
        value: 5,
        left: Empty,
        right: Empty,
    }));
}

#[test]
fn bt_test_add() {
    let mut mars_tree = NonEmpty(Box::new(TreeNode {
        value: "Mars",
        left: Empty,
        right: Empty,
    }));

    mars_tree.add("Pluto");
    mars_tree.add("Jupiter");

    println!("{mars_tree:?}");
}
