#![allow(unused)]
pub struct Queue {
    q: Vec<i32>,
}

impl Queue {
    pub fn last(&mut self) -> Option<i32> {
        self.q.pop()
    }

    pub fn push(&mut self, n: i32) -> &mut Queue {
        self.q.push(n);
        self
    }
    pub fn append(&mut self, nn: &[i32]) -> &mut Queue {
        self.q.extend_from_slice(nn);
        self
    }
}

#[test]
fn queue_test_push() {
    let mut que = Queue { q: vec![] };
    assert!(que.last().is_none());
    que.push(11);
    assert_eq!(que.last(), Some(11));
    assert!(que.last().is_none());

    que.push(11);
    que.push(12);
    que.push(13);
    assert_eq!(que.last(), Some(13));
    que.push(14).push(15).push(16);
    assert_eq!(que.last(), Some(16));
    que.append(&[17,18,19]);
    assert_eq!(que.last(), Some(19));

}
