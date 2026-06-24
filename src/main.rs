use towers::towers_multiset;

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let cubes: Vec<u64> = (0..n)
        .map(|_| iter.next().unwrap().parse().unwrap())
        .collect();

    let result = towers_multiset(&cubes);
    println!("{}", result);
}