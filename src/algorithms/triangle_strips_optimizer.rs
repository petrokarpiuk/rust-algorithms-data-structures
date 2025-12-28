use std::collections::{HashMap, HashSet, VecDeque};

/// Uses a dictionary and a priority queue
/// The problem is on page 91 of Algorithm Design Manual.
///
/// Neighbors in dual graph are triangles that share an edge. They are represented as { triangle_index: [adjacent_triangle_indices] }

#[derive(Debug)]
struct Triangle(pub usize, pub usize, pub usize);

pub struct TriangleStripOptimizer {
    triangles: Vec<Triangle>,
    adjacency_dual_graph: HashMap<usize, Vec<usize>>, // triangle index to adjacent triangles
}

impl TriangleStripOptimizer {
    pub fn new(triangles: Vec<Triangle>) -> Self {
        let adjacency = Self::build_adjacency_dual_graph(&triangles);

        TriangleStripOptimizer {
            triangles,
            adjacency_dual_graph: adjacency,
        }
    }

    fn build_adjacency_dual_graph(triangles: &Vec<Triangle>) -> HashMap<usize, Vec<usize>> {
        let mut edge_map = HashMap::new(); // edge [1,2] to triangle [1,2,3]; [2,3]:[1,2,3]
        let mut dual_graph_map: HashMap<usize, Vec<usize>> = HashMap::new(); //  if the edge is already used by another triangle, then add both triangles as adjacent

        for t_idx in 0..triangles.len() {
            let Triangle(a, b, c) = triangles[t_idx];
            let edges = [
                (a.min(b), a.max(b)),
                (b.min(c), b.max(c)),
                (c.min(a), c.max(a)),
            ];

            for edge in edges {
                if let Some(&existing_triangle_index) = edge_map.get(&edge) {
                    dual_graph_map
                        .entry(t_idx)
                        .or_default()
                        .push(existing_triangle_index);
                    dual_graph_map
                        .entry(existing_triangle_index)
                        .or_default()
                        .push(t_idx);
                } else {
                    edge_map.insert(edge, t_idx);
                }
            }
        }

        print!("dual_graph_map: {:?}\n", dual_graph_map);

        dual_graph_map
    }

    fn find_longest_strip(
        &self,
        start_triangle: usize,
        remaining_triangles: &HashSet<usize>,
    ) -> Vec<usize> {
        let mut strip = Vec::new();

        let mut visited = HashSet::new();
        let mut strips_finder_queue: VecDeque<usize> = VecDeque::new();

        strips_finder_queue.push_back(start_triangle);
        visited.insert(start_triangle);

        while let Some(triangle_idx) = strips_finder_queue.pop_front() {
            strip.push(triangle_idx);

            if let Some(neighbor_triangle_indices) = self.adjacency_dual_graph.get(&triangle_idx) {
                for &n_idx in neighbor_triangle_indices {
                    if remaining_triangles.contains(&n_idx) && !visited.contains(&n_idx) {
                        visited.insert(n_idx);
                        strips_finder_queue.push_back(n_idx);
                    }
                }
            }
        }

        strip
    }

    // repeatedly extracts the strip with the maximum length from the priority queue
    // for triangles that left, compute the longest possible strip (current, remaining_triangles), extract the strip and delete triangles from the remaining. repeat.
    fn compute_strips(&self) -> Vec<Vec<usize>> {
        let mut strips = vec![];
        let mut remaining_triangles: HashSet<usize> = (0..self.triangles.len()).collect();

        while !remaining_triangles.is_empty() {
            let mut best_strip = Vec::new();

            for &triangle in &remaining_triangles {
                let longest_strip = self.find_longest_strip(triangle, &remaining_triangles);

                if longest_strip.len() > best_strip.len() {
                    best_strip = longest_strip;
                }
            }

            for t in &best_strip {
                remaining_triangles.remove(t);
            }

            strips.push(best_strip);
        }

        strips
    }
}

#[cfg(test)]
mod tests {
    use crate::algorithms::triangle_strips_optimizer::*;
    #[test]
    fn should_find_simple() {
        let mesh = vec![Triangle(1, 2, 3), Triangle(2, 4, 3)];

        let optimizer = TriangleStripOptimizer::new(mesh);
        let strips = optimizer.compute_strips();

        assert_eq!(strips.len(), 1);
    }
}
