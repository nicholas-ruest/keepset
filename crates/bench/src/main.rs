fn main() {
    let result = keepset_bench::evaluate();
    println!(
        "{}",
        serde_json::to_string_pretty(&result).expect("benchmark result serializes")
    );
    if result["passed"] != true {
        std::process::exit(1);
    }
}
