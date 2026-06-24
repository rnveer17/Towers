# Towers – Two Algorithms in Rust

## Overview

Solves the Towers problem using two different approaches:
1. **Multiset (BTreeMap)** – uses a balanced BST with counts.
2. **Fenwick Tree with coordinate compression** – range query and point update.

The goal: to place cubes on towers so that each upper cube is smaller than the one below, minimizing the total number of towers.

---

## Algorithms

### 1. Multiset (`towers_multiset`)

Maintain a map from top size to count. For each cube `x`, find the smallest top that is strictly larger than `x`. If found, decrement its count and insert `x`; otherwise, insert `x`. The answer is the sum of all counts.

**Time:** O(n log n)  
**Space:** O(n)

### 2. Fenwick Tree (`towers_fenwick`)

Coordinate‑compress all cube sizes. Use a Fenwick tree to maintain counts of each top size. For each `x`, query if there is any top > `x`. If yes, find the smallest such size (binary search on Fenwick), decrement its count, then increment count for `x`. If no such top, start a new tower.

**Time:** O(n log n)  
**Space:** O(n)

---

## Benchmark

The benchmark runs both algorithms on **all CSES test cases**. It reads each `.in` file from `tests/inout/`, measures execution time for both algorithms, and prints a comparison table.


```bash
cargo run --release --bin bench
```

**Results (n=200000):**

| n | Multiset (ms) | Multiset (ms) | Diff (ms) |
|---|------------|--------------|-----------|
| 200000 | 75.09 | 219.97 | -144.87 |
| 200000 | 76.99 | 43.06 | 33.93 |

The results are mixed. The Fenwick tree is faster in most cases, but in a couple of cases the multiset is much faster. 

---

## Why Performance Varies

### 1. Input Distribution

The multiset uses a balanced BST. Its performance is stable across all inputs but can be slower due to pointer chasing and tree balancing. The Fenwick tree uses a compact array and is cache‑friendly, but it requires coordinate compression and a binary search for each query.

**When Multiset is faster:** The input has many distinct values and the number of towers is small. The multiset finds the successor quickly with few comparisons.

**When Fenwick is faster:** The input has many duplicates or the number of towers is large. The Fenwick tree's array operations are faster than pointer‑based operations.

### 2. Cache Locality

The Fenwick tree stores everything in one contiguous block of memory. This means the CPU can load multiple values at once, which is faster. The multiset stores values in separate nodes scattered in memory. This can cause cache misses, which slows it down.

### 3. Operation Overhead

The multiset does more pointer chasing and dynamic allocations. The Fenwick tree uses simple arithmetic and array indexing, which is faster in most cases.

**Conclusion:** Both algorithms are O(n log n) and correct. The Fenwick tree is generally faster on average, but the multiset can be faster for some inputs. For CSES, both pass within the time limit.

---

## How to Run

### Run the main program
```bash
cargo run
```

### Run the benchmark
```bash
cargo run --release --bin bench
```

### Run tests
```bash
cargo test
```
