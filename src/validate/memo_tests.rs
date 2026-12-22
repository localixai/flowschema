use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;

use super::{FREE, Memo};

#[test]
fn a_spent_count_keeps_each_answer_and_walks_once_for_it() {
    let (memo, walks) = (Memo::new(), AtomicUsize::new(0));
    let (a, b) = (json!(1), json!(1));
    let walk = || {
        walks.fetch_add(1, Ordering::Relaxed);
        true
    };
    for _ in 0..FREE {
        memo.held(1, &a, 0, walk);
    }
    walks.store(0, Ordering::Relaxed);
    for _ in 0..3 {
        assert!(memo.held(1, &a, 0, walk));
    }
    assert_eq!(walks.load(Ordering::Relaxed), 1);
    // Another value, another node and another depth of `$ref`s are other questions.
    memo.held(1, &b, 0, walk);
    memo.held(2, &a, 0, walk);
    memo.held(1, &a, 1, walk);
    assert_eq!(walks.load(Ordering::Relaxed), 4);
}

#[test]
fn a_node_marks_a_set_once_past_the_count() {
    let memo = Memo::new();
    for _ in 0..FREE {
        assert!(memo.unmarked(1, 7, 0));
    }
    assert!(memo.unmarked(1, 7, 0));
    assert!(!memo.unmarked(1, 7, 0));
    assert!(memo.unmarked(memo.run() + 1, 7, 0));
}
