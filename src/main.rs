// standard functionality for CLI args
use clap::Parser;


// A 2D point structure with floating-point xy-coordinates.
#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x: f64,
    y: f64,
}

// Implement methods for the Coordinate struct, including distance calculation
impl Coordinate {
    fn distance_to(&self, other: &Coordinate) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

// Sample set of coordinates for testing
fn sample_coordinates() -> Vec<Coordinate> {
    vec![
        Coordinate { x: 1.0, y: 2.0 },
        Coordinate { x: 4.0, y: 6.0 },
        Coordinate { x: -1.0, y: -3.0 },
        Coordinate { x: 6.0, y: 0.0 },
    ]
}

// Parse the order string into a vector
fn parse_order(arg: &str) -> Result<Vec<usize>, String> {

    // Split the input string by non-digit characters and collect the digit chunks
    let digit_chunks: Vec<&str> = arg 
        .split(|c: char | !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .collect();

    if digit_chunks.len() < 2 {
        return Err("At least two indices are required.".into());
    }   

    // Parse the digit chunks into 1-based indices
    let one_based: Vec<usize> = digit_chunks
        .iter()
        .map(|s| s.parse::<usize>().map_err(|_| format! ("Not a number: \"{s}\"")))
        .collect::<Result<Vec<usize>, _>>()
        .map_err(|_| "Failed to parse indices as usize.".to_string())?;

    // Convert 1-based indices to 0-based indices
    let zero_based: Vec<usize> = one_based
    .into_iter()
    .map(|n| {
        if n == 0 {
            Err("Indices must be 1-based and greater than 0.".to_string())
        } else {
            Ok(n - 1)
        }
    })
    .collect::<Result<Vec<_>, _>>()?;

Ok(zero_based)
}

// Calculate the total distance by summing distances between points in the given order
fn total_distance(coords: &[Coordinate], order: &[usize]) -> Result<f64, String> {

    if order.len() < 2 {
        return Err("Order must contain at least two indices.".into());
    }

    let mut total = 0.0;

    for window in order.windows(2) {
        let start_idx = window[0];
        let end_idx = window[1];

        if start_idx >= coords.len() || end_idx >= coords.len() {
            return Err(format!("Index out of bounds: {} or {}", start_idx, end_idx));
        }

        total += coords[start_idx].distance_to(&coords[end_idx]);
    }

    Ok(total)
}

// Define command-line arguments using clap
#[derive(Parser)]
#[command(name = "xy_distance")]
#[command(about = "Calculate total distance for a sequence of xy-coordinates")]
struct Args {
    /// The order of coordinates to visit (e.g., "1 to 3 to 2 to 4")
    order: String,
}

// Main function to parse arguments, compute the order, and calculate total distance
fn main() {
    let args = Args::parse();
    let order_str = &args.order;
    let order = match parse_order(order_str) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("Error parsing order: {}", e);
            std::process::exit(1);
        }
    };
    let coords = sample_coordinates();
    match total_distance(&coords, &order) {
        Ok(distance) => println!("Total distance: {:.2}", distance),
        Err(e) => {
            eprintln!("Error calculating distance: {}", e);
            std::process::exit(1);
        }
    }
}