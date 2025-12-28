/// Implements Insertion Sort Algorithm
///
/// Time Complexity - O(n²)
///
/// Space Complexity O(1)
pub fn insertion_sort(mut arr: Vec<i32>) -> Vec<i32> {
    for i in 1..arr.len() {
        let element = arr[i];
        let mut checked_index = i;

        // moving current elem to the left. all bigger elements will be moved to the right
        while checked_index > 0 && arr[checked_index - 1] > element {
            println!(
                "Arr {:?}, current element={}, checked index={}",
                arr, element, checked_index
            );
            let previous_element = arr[checked_index - 1];

            arr[checked_index] = previous_element;

            checked_index -= 1;
        }

        arr[checked_index] = element;
    }

    arr
}

#[cfg(test)]
mod tests {
    use crate::algorithms::insertion_sort::insertion_sort;

    #[test]
    fn should_sort() {
        let result = insertion_sort(vec![6, 5, 3, 1, 2]);
        assert_eq!(result, vec![1, 2, 3, 5, 6])
    }
}
