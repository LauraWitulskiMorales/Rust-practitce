// Graph representation using adjacency list
pub struct Graph {
    pub adj: Vec<Vec<(usize, f64)>>, // adjacency list: (neighbour, weight)
    pub n: usize, // number of nodes
}

impl Graph {
    // Create new graph with n nodes
    pub fn new(n: usize) -> Self {
        Graph {
            adj: vec![vec![]; n],
            n,
        }
    }

    // Add undirected edge between u and v with weight w
    pub fn add_edge(&mut self, u: usize, v: usize, w: f64) {
        self.adj[u].push((v, w));
        self.adj[v].push((u, w));
    }

    // Create sample graph with 4 nodes and predefined edges
    pub fn sample_graph() -> Self {
        let mut graph = Graph::new(4);
        // Based on original distances
        graph.add_edge(0, 1, 5.0);
        graph.add_edge(0, 2, 5.385164807134504);
        graph.add_edge(0, 3, 5.385164807134504);
        graph.add_edge(1, 2, 9.219544457292887);
        graph.add_edge(1, 3, 6.324555320336759);
        graph.add_edge(2, 3, 9.486832980505138);
        graph
    }
}