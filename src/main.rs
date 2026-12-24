fn main() {
    let pattern = std::env::args().nth(1).expect("no pattern has found");
    let path = std::env::args().nth(2).expect("no string path found");

    println!("Pattern: {} and Path: {}", pattern, path);
}
