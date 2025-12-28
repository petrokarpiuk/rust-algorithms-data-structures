/// Implements a substring search algorithm
///
/// Time Complexity - O(n²)
///
/// Space Complexity O(1)
///
/// Better algorithms: Knuth–Morris–Pratt (KMP) or Rabin–Karp. They avoid re-checking characters on mismatches and run in O(n + m).
///
pub fn substring_search(text: &str, pattern: &str) -> bool {
    let text_chars: Vec<char> = text.chars().collect();
    let pattern_chars: Vec<char> = pattern.chars().collect();

    let text_len = text_chars.len();
    let pattern_len = pattern_chars.len();

    for start_elem_idx in 0..text_len {
        let mut next_elem_idx = start_elem_idx;

        // hi -> hi
        while next_elem_idx < text_len && next_elem_idx < start_elem_idx + pattern_len {
            let pattern_idx = next_elem_idx - start_elem_idx;

            if text_chars[next_elem_idx] == pattern_chars[pattern_idx] {
                if pattern_idx == pattern_chars.len() - 1 {
                    return true;
                }

                next_elem_idx += 1;
            } else {
                break;
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::algorithms::substring_search_pattern::substring_search;
    #[test]
    fn should_find_simple() {
        let result = substring_search("hi", "hi");
        assert_eq!(result, true)
    }

    #[test]
    fn should_find() {
        let result = substring_search("Hello kitty", "kitty");
        assert_eq!(result, true)
    }

    #[test]
    fn should_not_match() {
        let result = substring_search("Hello kitty", "water");
        assert_eq!(result, false)
    }
}
