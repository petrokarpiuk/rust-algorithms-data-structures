/// Implements a Merge Sort Algorithm
///
/// Time Complexity - O(n log n)
///
/// Space Complexity O(log n)
///
pub fn merge(mut left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut left_i = 0;
    let mut right_i = 0;

    let mut merged: Vec<i32> = Vec::new();


    while left_i < left.len() && right_i < right.len() {

        if left[left_i] < right[right_i] {
            merged.push(left[left_i]);
            left_i += 1;
        } else {
            merged.push(right[right_i]);
            right_i += 1;

        }
    }

    // if left and right are not equals, there will still be elems in one of them. Append them to an end.
    if left_i < left.len() {
        merged.extend_from_slice(&left[left_i..]);
    }


    if right_i < right.len() {
        merged.extend_from_slice(&&right[right_i..]);
    }

    merged
}


pub fn merge_sort(mut arr: Vec<i32>) -> Vec<i32> {
    if arr.len() < 2 {
        arr
    } else {
        let half_index = arr.len() / 2;
        let left = merge_sort(arr[0..half_index].to_vec());
        let right = merge_sort(arr[half_index..].to_vec());

        merge(left, right)
    }
}

#[cfg(test)]
mod tests {
    use crate::algorithms::sorting::merge_sort::merge_sort;

    #[test]
    fn should_sort() {
        let result = merge_sort(vec![6, 5, 3, 1, 2]);
        assert_eq!(result, vec![1, 2, 3, 5, 6])
    }
}
