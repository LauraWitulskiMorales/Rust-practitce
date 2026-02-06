// CLI argument parsing
use clap::Parser;

mod path;
mod graph;

// Command-line arguments definition
#[derive(Parser)]
#[command(name = "xy_distance")]
#[command(about = "Find the shortest hamiltonian path through a set of coordinates")]

struct Args {
    /// The starting node index (0-based)
    start: usize,
}

// Parse args, validate input, and compute shortest Hamiltonian path
fn main() {
    let args = Args::parse();
    let start = args.start;
    let graph = graph::Graph::sample_graph();
    
    // Validate start index
    if start >= graph.n {
        eprintln!("Error: Start index must be between 0 and {}", graph.n - 1);
        std::process::exit(1);
    }
    
    // Find and display result
    let (path, cost) = path::find_hamiltonian_path(&graph, start);
    
    if cost.is_finite() {
        let path_str = path.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" -> ");
        println!("Shortest Hamiltonian path: {} with total cost: {:.2}", path_str, cost);
    } else {
        eprintln!("No Hamiltonian path found.");
        std::process::exit(1);
    }
}