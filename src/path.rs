use crate::graph::Graph;

// Find shortest Hamiltonian path starting from given node using DFS
pub fn find_hamiltonian_path(graph: &Graph, start: usize) -> (Vec<usize>,f64) {
    let mut path = vec![start];
    let mut min_cost = f64::INFINITY;
    let mut best_path = Vec::new();
    let mut visited = vec![false; graph.n];
    visited[start] = true;

    dfs(graph, start, &mut visited, &mut path, 0.0, &mut min_cost, &mut best_path);

    (best_path, min_cost)
}

// Depth-first search to explore all possible paths
fn dfs(
    graph: &Graph,
    current: usize,
    visited: &mut Vec<bool>,
    path: &mut Vec<usize>,
    cost: f64,
    min_cost: &mut f64,
    best_path: &mut Vec<usize>,
) {
    // Update best path if complete path found
    if path.len() == graph.n {
        if cost < *min_cost {
            *min_cost = cost;
            *best_path = path.clone();
        }
        return;
    }

    // Explore unvisited neighbors
    for &(neighbor, weight) in &graph.adj[current] {
        if !visited[neighbor] {
            visited[neighbor] = true;
            path.push(neighbor);
            dfs(graph, neighbor, visited, path, cost + weight, min_cost, best_path);
            path.pop();
            visited[neighbor] = false;
        }
    }
}

