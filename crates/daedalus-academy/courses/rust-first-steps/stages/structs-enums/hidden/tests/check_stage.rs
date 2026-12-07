use academy_rust::*;

#[test]
fn adds_and_completes() {
    let mut list = TodoList::new();
    list.add("write tests");
    list.add("ship");
    assert_eq!(list.pending(), 2);
    assert!(list.complete(0));
    assert_eq!(list.tasks[0].status, Status::Done);
    assert_eq!(list.pending(), 1);
    assert!(!list.complete(7));
    assert_eq!(list.tasks[1].title, "ship");
}
