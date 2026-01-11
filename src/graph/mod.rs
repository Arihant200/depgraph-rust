use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Display};

#[allow(dead_code)]
pub struct Graph<V> {
    pub vertices: HashMap<u64, V>,
    pub adjacencies: HashMap<u64, HashSet<u64>>,
}

#[allow(dead_code)]
impl<V> Graph<V>
where
    V: Display + Clone + Debug,
{
    pub fn new() -> Self {
        Self {
            vertices: HashMap::new(),
            adjacencies: HashMap::new(),
        }
    }

    pub fn push_vertice(&mut self, id: u64, vertex: V) {
        self.vertices.insert(id, vertex);
    }

    pub fn push_edge(&mut self, src: u64, dest: u64) {
        self.adjacencies
            .entry(src)
            .or_insert_with(HashSet::new)
            .insert(dest);
        
        // Ensure the destination exists in the map too
        self.adjacencies.entry(dest).or_insert_with(HashSet::new);
    }

    pub fn generate_dot(&self) -> String {
        let mut dot = String::from("digraph dependencies {\n");

        for (id, file_name) in &self.vertices {
            if let Some(neighbors) = self.adjacencies.get(id) {
                for neighbor_id in neighbors {
                    if let Some(neighbor_name) = self.vertices.get(neighbor_id) {
                        dot.push_str(&format!("    {:?} -> {:?};\n", file_name, neighbor_name));
                    }
                }
            }
        }

        dot.push_str("}\n");
        dot
    }

    pub fn detect_cycles(&self) -> Vec<Vec<u64>> {
        let mut cycles = Vec::new();
        let mut visited = HashSet::new();
        let mut recursion_stack = HashSet::new();

        // Use an empty set for nodes that have no neighbors
        let empty_set = HashSet::new();

        for start_node in self.vertices.keys() {
            if visited.contains(start_node) {
                continue;
            }

            // FIX: Safely get neighbors. If None (leaf node), use empty iterator.
            let neighbors = self.adjacencies.get(start_node).unwrap_or(&empty_set).iter();
            
            let mut stack = vec![(*start_node, neighbors)];
            recursion_stack.insert(*start_node);

            while let Some((parent, mut children)) = stack.pop() {
                if let Some(child) = children.next() {
                    stack.push((parent, children));

                    if recursion_stack.contains(child) {
                        let mut cycle_path: Vec<u64> = stack.iter().map(|(n, _)| *n).collect();
                        cycle_path.push(*child);
                        cycles.push(cycle_path);
                    } else if !visited.contains(child) {
                        recursion_stack.insert(*child);
                        
                        // FIX: Safely get child neighbors
                        let child_neighbors = self.adjacencies.get(child).unwrap_or(&empty_set).iter();
                        stack.push((*child, child_neighbors));
                    }
                } else {
                    recursion_stack.remove(&parent);
                    visited.insert(parent);
                }
            }
        }
        cycles
    }
}