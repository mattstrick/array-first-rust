use array_first::{first, first_n};

#[test]
fn test_first() {
    let v = vec!["a", "b", "c", "d", "e", "f"];
    assert_eq!(first(&v), Some(&"a"));
}

#[test]
fn test_first_empty() {
    let v: Vec<&str> = vec![];
    assert_eq!(first(&v), None);
}

#[test]
fn test_first_n() {
    let v = vec!["a", "b", "c", "d", "e", "f"];
    assert_eq!(first_n(&v, 3), Some(vec!["a", "b", "c"]));
}

#[test]
fn test_first_n_one() {
    let v = vec!["a", "b", "c"];
    assert_eq!(first_n(&v, 1), Some(vec!["a"]));
}
