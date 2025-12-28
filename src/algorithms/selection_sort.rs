/// Implements Selection Sort Algorithm
///
/// Inserts the smallest next element into a current position.
///
/// Time Complexity - O(n²)
///
/// Space Complexity O(1)
///
pub fn selection_sort(mut arr: Vec<i32>) -> Vec<i32> {
    let len = arr.len();

    for idx in 0..len {
        let mut min_idx = idx;
        let mut checked_elem_idx = idx + 1;

        while checked_elem_idx < arr.len() {
            if arr[checked_elem_idx] < arr[min_idx] {
                min_idx = checked_elem_idx;
            }

            checked_elem_idx += 1;
        }
        arr.swap(idx, min_idx);
    }

    arr
}

#[cfg(test)]
mod tests {
    use crate::algorithms::selection_sort::selection_sort;

    #[test]
    fn should_sort() {
        let result = selection_sort(vec![6, 5, 3, 1, 2]);
        assert_eq!(result, vec![1, 2, 3, 5, 6])
    }
}
