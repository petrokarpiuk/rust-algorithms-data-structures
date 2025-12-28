# Rust Algorithms and Data Structures

A learning repository implementing fundamental algorithms and data structures in Rust. This project serves as a hands-on exploration of classic computer science concepts while practicing Rust programming.

## Contents

### String Algorithms

| Algorithm | Time Complexity | Space Complexity | File |
|-----------|----------------|------------------|------|
| **Substring Search** | O(n·m) | O(1) | [substring_search_pattern.rs](src/algorithms/substring_search_pattern.rs) |

> Note: Better alternatives include Knuth-Morris-Pratt (KMP) or Rabin-Karp algorithms with O(n + m) complexity.


### Sorting Algorithms

| Algorithm | Time Complexity | Space Complexity | File |
|-----------|----------------|------------------|------|
| **Quick Sort** | O(n log n) average, O(n²) worst | O(log n) | [quicksort.rs](src/algorithms/quicksort.rs) |
| **Merge Sort** | O(n log n) | O(n) | [merge_sort.rs](src/algorithms/merge_sort.rs) |
| **Insertion Sort** | O(n²) | O(1) | [insertion_sort.rs](src/algorithms/insertion_sort.rs) |
| **Selection Sort** | O(n²) | O(1) | [selection_sort.rs](src/algorithms/selection_sort.rs) |

### Specialized Algorithms

- **Pyramidal Number Knapsack** - Explores the conjecture that every integer can be represented as the sum of at most 5 pyramidal numbers. [pyramidal_number_knapsack_two_methods.rs](src/algorithms/pyramidal_number_knapsack_two_methods.rs)

- **Triangle Strips Optimizer** - Graph-based algorithm for optimizing triangle mesh rendering by finding longest connected strips. [triangle_strips_optimizer.rs](src/algorithms/triangle_strips_optimizer.rs)


### Data Structures

| Data Structure | Search | Insert | File |
|---------------|--------|--------|------|
| **Binary Search Tree** | O(log n) average, O(n) worst | O(log n) average, O(n) worst | [binary_search_tree.rs](src/data_structures/binary_search_tree.rs) |

## Getting Started

### Prerequisites

- Rust 2021 edition or later
- Cargo (comes with Rust)

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Running Individual Tests

```bash
# Test a specific algorithm
cargo test quicksort
cargo test binary_search_tree
```

## References

- [The Algorithm Design Manual](https://www.algorist.com/) by Steven S. Skiena
- [Rust Documentation](https://doc.rust-lang.org/)
- [Algorithms, 4th Edition](https://algs4.cs.princeton.edu/) by Robert Sedgewick and Kevin Wayne
