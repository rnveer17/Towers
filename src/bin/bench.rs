use std::time::Instant;
use std::hint::black_box;
use towers::{towers_multiset, towers_fenwick};
use std::fs;

fn main() {
    let test_dir = "tests/inout";
    let mut test_cases = Vec::new();

    if let Ok(entries) = fs::read_dir(test_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("in") {
                let output_file = path.with_extension("out");
                if output_file.exists() {
                    test_cases.push(path);
                }
            }
        }
    }

    if test_cases.is_empty() {
        println!("No test cases found. Run `cargo build` first.");
        return;
    }

    test_cases.sort();

    println!("{:>10} | {:>15} | {:>15} | {:>15}",
             "n", "Multiset (ms)", "Fenwick (ms)", "Diff (ms)");
    println!("{:-<10}-+-{:-<15}-+-{:-<15}-+-{:-<15}", "", "", "", "");

    for input_file in &test_cases {
        let content = fs::read_to_string(input_file).unwrap();
        let mut iter = content.split_whitespace();

        let n: usize = iter.next().unwrap().parse().unwrap();
        let cubes: Vec<u64> = (0..n)
            .map(|_| iter.next().unwrap().parse().unwrap())
            .collect();

        let start = Instant::now();
        let _ = black_box(towers_multiset(&cubes));
        let dur_multiset = start.elapsed();

        let start = Instant::now();
        let _ = black_box(towers_fenwick(&cubes));
        let dur_fenwick = start.elapsed();

        let multiset_ms = dur_multiset.as_secs_f64() * 1000.0;
        let fenwick_ms = dur_fenwick.as_secs_f64() * 1000.0;
        let diff_ms = multiset_ms - fenwick_ms;

        println!(
            "{:>10} | {:>15.2} | {:>15.2} | {:>15.2}",
            n, multiset_ms, fenwick_ms, diff_ms
        );
    }
}