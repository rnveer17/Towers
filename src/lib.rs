use std::collections::BTreeMap;

// ============================================================
// Approach 1: Multiset (BTreeMap with counts)
// ============================================================
// Maintain a map from top size to count.
// For each cube x, find the smallest top > x.
// If found, decrement its count (remove if zero) and insert x.
// Otherwise, insert x.
//
// Time: O(n log n) | Space: O(n)
// ============================================================
pub fn towers_multiset(cubes: &[u64]) -> usize {
    let mut tops: BTreeMap<u64, usize> = BTreeMap::new();

    for &x in cubes {
        // Find the smallest top > x
        if let Some((&top, _)) = tops.range((x + 1)..).next() {
            // Remove one occurrence of top
            let count = tops.get_mut(&top).unwrap();
            *count -= 1;
            if *count == 0 {
                tops.remove(&top);
            }
        }
        // Insert x
        *tops.entry(x).or_insert(0) += 1;
    }

    tops.values().sum()
}

// ============================================================
// Approach 2: Fenwick Tree (with coordinate compression)
// ============================================================
// Coordinate compress all cube sizes. Use a Fenwick tree to
// maintain counts of top sizes. For each x, query for the
// smallest size > x that has a positive count.
// If found, decrement its count; otherwise, increment count for x.
//
// Time: O(n log n) | Space: O(n)
// ============================================================
pub fn towers_fenwick(cubes: &[u64]) -> usize {
    if cubes.is_empty() {
        return 0;
    }

    let mut vals: Vec<u64> = cubes.to_vec();
    vals.sort_unstable();
    vals.dedup();

    let n = vals.len();
    let mut bit = Fenwick::new(n);

    let mut total_towers = 0;

    for &x in cubes {
        let idx = vals.binary_search(&x).unwrap() + 1; // 1‑based

        let prefix_x = bit.query(idx);
        let total = bit.query(n);

        if total > prefix_x {
            let target = prefix_x + 1;
            let pos = bit.lower_bound(target);
            bit.add(pos, -1);
            bit.add(idx, 1);
        } else {
            bit.add(idx, 1);
            total_towers += 1;
        }
    }

    total_towers
}

// Fenwick tree (Binary Indexed Tree)
struct Fenwick {
    tree: Vec<i64>,
    n: usize,
}

impl Fenwick {
    fn new(n: usize) -> Self {
        Fenwick {
            tree: vec![0; n + 1],
            n,
        }
    }

    fn add(&mut self, mut i: usize, delta: i64) {
        while i <= self.n {
            self.tree[i] += delta;
            i += i & (!i + 1);
        }
    }

    fn query(&self, mut i: usize) -> i64 {
        let mut sum = 0;
        while i > 0 {
            sum += self.tree[i];
            i -= i & (!i + 1);
        }
        sum
    }

    fn lower_bound(&self, mut target: i64) -> usize {
        let mut idx = 0;
        let mut bit_mask = 1 << (self.n.ilog2() + 1);
        while bit_mask > 0 {
            let next = idx + bit_mask;
            if next <= self.n && self.tree[next] < target {
                target -= self.tree[next];
                idx = next;
            }
            bit_mask >>= 1;
        }
        idx + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let cubes = vec![3, 8, 2, 1, 5];
        assert_eq!(towers_multiset(&cubes), 2);
        assert_eq!(towers_fenwick(&cubes), 2);
    }

    #[test]
    fn test_increasing() {
        let cubes = vec![1, 2, 3, 4, 5];
        assert_eq!(towers_multiset(&cubes), 5);
        assert_eq!(towers_fenwick(&cubes), 5);
    }

    #[test]
    fn test_decreasing() {
        let cubes = vec![5, 4, 3, 2, 1];
        assert_eq!(towers_multiset(&cubes), 1);
        assert_eq!(towers_fenwick(&cubes), 1);
    }

    #[test]
    fn test_duplicates() {
        let cubes = vec![5, 5, 5];
        assert_eq!(towers_multiset(&cubes), 3);
        assert_eq!(towers_fenwick(&cubes), 3);
    }

    #[test]
    fn both_agree() {
        let cases = vec![
            vec![3, 8, 2, 1, 5],
            vec![1, 2, 3, 4, 5],
            vec![5, 4, 3, 2, 1],
            vec![5, 5, 5],
            vec![1, 5, 2, 4, 3],
        ];
        for cubes in cases {
            assert_eq!(towers_multiset(&cubes), towers_fenwick(&cubes));
        }
    }
}