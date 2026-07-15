use sonic_rs::{get_many, PointerTree};

fn main() {
    std::thread::Builder::new()
        .name("get_many_repro".into())
        .stack_size(1024 * 1024)
        .spawn(|| {
            let depth = 10_000;
            let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
            let json = format!(r#"{{"ignored":{nested},"wanted":1}}"#);
            let mut tree = PointerTree::new();
            tree.add_path(["wanted"]);

            println!("{:?}", get_many(&json, &tree));
        })
        .unwrap()
        .join()
        .unwrap();
}
