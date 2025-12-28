use std::collections::HashSet;

/// Implements a knapsack two methods algorithm
///
/// A pyramidal number is a number of the form (m3 − m) / 6, for m >= 2.
/// Thus, the first several pyramidal numbers are 1, 4, 10, 20, 35, 56, 84, 120, and 165.
/// The conjecture is that every integer can be represented by the sum of at most 5 such pyramidal numbers.
///
/// Time Complexity - O(n²)
///
/// Space Complexity O(1)
///
///
pub fn pyramidal_number_knapsack(input_number: u64, max_number: u64) -> u8 {
    if input_number == 0 {
        return 0;
    }

    let single_num_pyramids: Vec<u64> = build_single_num_pyramids(max_number);
    let pyramids_set: HashSet<u64> = single_num_pyramids.iter().copied().collect();

    if pyramids_set.contains(&input_number) {
        return 1;
    }

    let sum_two_pyramidal_nums: Vec<u64> =
        build_sum_two_pyramid_nums(max_number, &single_num_pyramids);

    if sum_two_pyramidal_nums.contains(&input_number) {
        return 2;
    }

    println!(
        "Pyramid numbers = {:?}, sum two size = {:?}",
        single_num_pyramids.len(),
        sum_two_pyramidal_nums.len()
    );

    for p in single_num_pyramids {
        if p > input_number {
            break;
        };

        let rest = input_number - p;

        if sum_two_pyramidal_nums.contains(&rest) {
            return 3;
        }
    }

    for p_two in &sum_two_pyramidal_nums {
        if *p_two > input_number {
            break;
        };

        let rest = input_number - p_two;

        if sum_two_pyramidal_nums.contains(&rest) {
            return 4;
        }
    }

    5
}

fn build_sum_two_pyramid_nums(max_num: u64, single_num_pyramids: &Vec<u64>) -> Vec<u64> {
    let mut sums: Vec<u64> = Vec::new();

    for n1 in single_num_pyramids {
        for n2 in single_num_pyramids {
            let sum = n1 + n2;

            if sum > max_num {
                break;
            }

            sums.push(sum)
        }
    }

    sums.sort_unstable();
    sums.dedup();

    sums
}

fn build_single_num_pyramids(max_num: u64) -> Vec<u64> {
    let mut curr_num = 1;
    let mut pyramids: Vec<u64> = Vec::new();

    while curr_num <= max_num {
        let pyramidal_num = to_pyramidal_number(curr_num);

        if pyramidal_num > max_num {
            break;
        }

        pyramids.push(pyramidal_num);

        curr_num += 1
    }

    pyramids
}

fn to_pyramidal_number(number: u64) -> u64 {
    return (number.pow(3) - number) / 6;
}

#[cfg(test)]
mod tests {
    use crate::algorithms::pyramidal_number_knapsack_two_methods::pyramidal_number_knapsack;
    #[test]
    fn should_check_numbers() {
        let test_cases = vec![(169, 4)];

        for (k, expected) in test_cases {
            let result = pyramidal_number_knapsack(k, 1_000_000_000);

            assert_eq!(
                result, expected,
                "k = {} expected {}, got {}",
                k, expected, result
            );
        }
    }

    #[test]
    fn should_return_false_for_zero_and_one() {
        assert_eq!(pyramidal_number_knapsack(0, 1_000_000), 0);
        assert_eq!(pyramidal_number_knapsack(1, 1_000_000), 0);
    }
}
