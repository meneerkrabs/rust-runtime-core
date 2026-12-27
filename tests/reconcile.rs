use rust_runtime_core::sync::*;
#[test]
fn local_add_after_remove_in_same_second_wins() {
    let removed = next_stamp(10, 10);
    assert!(next_stamp(10, removed) > removed);
}
#[test]
fn clock_rollback_and_exhaustion() {
    assert_eq!(next_stamp(2, 8), 9);
    assert_eq!(next_stamp(20, 8), 20);
    assert_eq!(next_stamp(1, i64::MAX), i64::MAX);
}
#[test]
fn disabled_round_does_nothing() {
    let result: Result<usize, ()> =
        round::<u8, _, _>(false, || panic!(), |_| panic!(), |_| panic!());
    assert_eq!(result, Ok(0));
}
#[test]
fn failed_push_never_merges() {
    let result: Result<usize, _> = round(
        true,
        || Ok(vec![1]),
        |local| {
            assert_eq!(local, [1]);
            Err("offline")
        },
        |_| panic!(),
    );
    assert_eq!(result, Err("offline"));
}
#[test]
fn snapshot_failure_prevents_push() {
    let result: Result<usize, _> =
        round::<u8, _, _>(true, || Err("read"), |_| panic!(), |_| panic!());
    assert_eq!(result, Err("read"));
}
#[test]
fn partial_reply_does_not_infer_deletions() {
    for reply in [vec![], vec![3]] {
        let result: Result<Vec<i32>, ()> =
            round(true, || Ok(vec![1, 2]), |_| Ok(reply.clone()), Ok);
        assert_eq!(result, Ok(reply));
    }
}
#[test]
fn merge_failure_propagates() {
    let result: Result<usize, _> = round(true, || Ok(vec![1]), |_| Ok(vec![2]), |_| Err("write"));
    assert_eq!(result, Err("write"));
}
#[test]
fn garbage_records_are_ignored() {
    for (id, at) in [(" ", 1), ("x", 0), ("x", -1)] {
        assert_eq!(Change::new(id, at, false, 0), None);
    }
}
#[test]
fn only_strictly_newer_tombstones_remove() {
    let t = Change::new(" x ", 9, true, 0).unwrap();
    assert_eq!(t.id, "x");
    assert_eq!(t.resolve(Some(8), None), Action::Delete { removed: true });
    for at in [9, 10] {
        assert_eq!(t.resolve(Some(at), None), Action::Keep);
    }
    assert_eq!(t.resolve(None, Some(8)), Action::Delete { removed: false });
}
#[test]
fn remote_add_edit_and_stale_resurrection() {
    let r = Change::new("a", 9, false, 0).unwrap();
    assert_eq!(
        r.resolve(None, Some(8)),
        Action::Upsert {
            added: true,
            created: 9
        }
    );
    assert_eq!(r.resolve(Some(8), Some(9)), Action::Keep);
    assert_eq!(r.resolve(Some(10), Some(8)), Action::Keep);
    assert_eq!(
        Change::new("a", 9, false, 3)
            .unwrap()
            .resolve(Some(8), None),
        Action::Upsert {
            added: false,
            created: 3
        }
    );
}
#[test]
fn order_is_newest_first_with_stable_ties() {
    let mut rows = [("z", 2, 1), ("b", 3, 2), ("a", 3, 3), ("a", 3, 4)];
    order(&mut rows, |r| (r.1, r.0));
    assert_eq!(rows.map(|r| r.2), [3, 4, 2, 1]);
}
