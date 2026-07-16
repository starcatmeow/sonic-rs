use sonic_rs::{get, get_many, PointerTree};

fn main() {
    let json = r#"{"a": 1, "a": 2, "b": 3}"#;

    let a = get(json, ["a"]).unwrap();

    let mut tree = PointerTree::new();
    tree.add_path(["a"]);
    tree.add_path(["b"]);

    let many = get_many(json, &tree).unwrap();
    let many = many
        .iter()
        .map(|value| value.as_ref().map(|value| value.as_raw_str()))
        .collect::<Vec<_>>();

    println!("get([a]): {}", a.as_raw_str());
    println!("get_many([a], [b]): {many:?}");
}
