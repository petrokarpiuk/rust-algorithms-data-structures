/// Implements a QuickSort Algorithm
///
/// Time Complexity - O(n log n)
///
/// Space Complexity O(log n)
///
pub fn quicksort(mut arr: Vec<i32>) -> Vec<i32> {
    if arr.len() < 2 {
        return arr;
    }

    let pivot_idx = arr.len() / 2;
    let pivot = arr.remove(pivot_idx);

    let mut left = Vec::new();
    let mut right = Vec::new();

    for elem in arr {
        if elem < pivot {
            left.push(elem);
        } else {
            right.push(elem);
        }
    }

    let mut sorted_left = quicksort(left);
    let mut sorted_right = quicksort(right);

    sorted_left.push(pivot);

    sorted_left.append(&mut sorted_right);

    sorted_left
}


#[cfg(test)]
mod tests {
    use crate::algorithms::sorting::quicksort::quicksort;

    #[test]
    fn should_sort() {
        let result = quicksort(vec![6, 5, 3, 1, 2]);
        assert_eq!(result, vec![1, 2, 3, 5, 6])
    }
}
