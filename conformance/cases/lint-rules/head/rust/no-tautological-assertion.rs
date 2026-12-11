#[test]
fn adds() {
    assert!(true);
    assert_eq!(1 + 1, 2);
    assert!(2 == 2, "adds");
    assert_eq!(add(1, 2), 3);
    let total = add(1, 2);
    assert_eq!(total, total);
    assert!(false, "unreachable");
}
