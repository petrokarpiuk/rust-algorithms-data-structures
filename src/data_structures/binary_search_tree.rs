use std::cmp::Ordering;

/// Implements Binary Search Tree Data structure
///
/// Time Complexity - Log(n) for a well balanced tree. Worst case - n.
///

#[derive(Debug)]
struct Node<T: Ord> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct BinarySearchTree<T: Ord> {
    root: Option<Box<Node<T>>>,
}

impl<T: Ord> Node<T> {
    pub fn new(value: T) -> Self {
        Node {
            value,
            left: None,
            right: None,
        }
    }

    fn min(&self) -> &Self {
        match &self.left {
            Some(left) => left.min(),
            None => self,
        }
    }
    fn max(&self) -> &Self {
        match &self.right {
            Some(right) => right.max(),
            None => self,
        }
    }
}

impl<T: Ord> BinarySearchTree<T> {
    pub fn new() -> Self {
        BinarySearchTree { root: None }
    }

    pub fn insert_value(&mut self, key: T) {
        self.root = Self::insert_node(self.root.take(), key);
    }

    pub fn insert_node(parent: Option<Box<Node<T>>>, value: T) -> Option<Box<Node<T>>> {
        match parent {
            Some(mut node) => {
                if value < node.value {
                    node.left = Self::insert_node(node.left.take(), value);
                } else if value > node.value {
                    node.right = Self::insert_node(node.right.take(), value);
                }
                Some(node)
            }
            None => Some(Box::new(Node::new(value))),
        }
    }

    pub fn search(&self, value: &T) -> bool {
        let mut current = &self.root;

        while let Some(node) = current {
            current = match value.cmp(&node.value) {
                Ordering::Less => &node.left,
                Ordering::Greater => &node.right,
                Ordering::Equal => return true,
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use crate::data_structures::binary_search_tree::BinarySearchTree;

    #[test]
    fn should_find() {
        let mut bst: BinarySearchTree<i32> = BinarySearchTree::new();

        bst.insert_value(100);
        bst.insert_value(90);
        bst.insert_value(80);
        bst.insert_value(70);
        bst.insert_value(120);
        bst.insert_value(130);
        bst.insert_value(140);

        let result = bst.search(&140);

        assert_eq!(result, true)
    }

    #[test]
    fn should_not_find() {
        let mut bst: BinarySearchTree<i32> = BinarySearchTree::new();

        bst.insert_value(100);
        let result = bst.search(&140);

        assert_eq!(result, false)
    }
}
