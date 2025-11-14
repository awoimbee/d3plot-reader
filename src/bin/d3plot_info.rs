//! Command-line utility for inspecting d3plot files
//!
//! This utility provides information about d3plot files, including
//! header information, geometry statistics, and time step data.

use d3plot::D3plot;
use std::env;
use std::process;

fn print_usage() {
    eprintln!("Usage: d3plot-info <d3plot_file>");
    eprintln!();
    eprintln!("Description:");
    eprintln!("  Display information about an LS-DYNA d3plot file");
    eprintln!();
    eprintln!("Example:");
    eprintln!("  d3plot-info d3plot");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        print_usage();
        process::exit(1);
    }

    let file_path = &args[1];

    // Check for help flag
    if file_path == "-h" || file_path == "--help" {
        print_usage();
        process::exit(0);
    }

    println!("Reading d3plot file: {}", file_path);
    println!("{}", "=".repeat(80));

    // Open and read the d3plot file
    let d3plot = match D3plot::open(file_path) {
        Ok(d3plot) => d3plot,
        Err(e) => {
            eprintln!("Error reading d3plot file: {}", e);
            process::exit(1);
        }
    };

    // Print header information
    println!("\n{}", d3plot.header());

    // Print geometry information
    println!("{}", d3plot.geometry());

    // Print state information
    println!("Time Steps:");
    println!("  Total States: {}", d3plot.num_states());

    if d3plot.num_states() > 0 {
        // Print first state
        if let Some(first_state) = d3plot.state(0) {
            println!("\n  First State:");
            println!("    Time: {:.6} s", first_state.time());
            if let Some(ke) = first_state.kinetic_energy() {
                println!("    Kinetic Energy: {:.6e}", ke);
            }
            if let Some(ie) = first_state.internal_energy() {
                println!("    Internal Energy: {:.6e}", ie);
            }
        }

        // Print last state
        if let Some(last_state) = d3plot.state(d3plot.num_states() - 1) {
            println!("\n  Last State:");
            println!("    Time: {:.6} s", last_state.time());
            if let Some(ke) = last_state.kinetic_energy() {
                println!("    Kinetic Energy: {:.6e}", ke);
            }
            if let Some(ie) = last_state.internal_energy() {
                println!("    Internal Energy: {:.6e}", ie);
            }
        }

        // Print time range
        if d3plot.num_states() > 1 {
            let first_time = d3plot.state(0).map(|s| s.time()).unwrap_or(0.0);
            let last_time = d3plot
                .state(d3plot.num_states() - 1)
                .map(|s| s.time())
                .unwrap_or(0.0);
            println!("\n  Time Range: {:.6} - {:.6} s", first_time, last_time);
            println!(
                "  Time Step (avg): {:.6} s",
                (last_time - first_time) / (d3plot.num_states() - 1) as f32
            );
        }
    }

    // Print file information
    println!("\nFiles:");
    for (i, path) in d3plot.file_paths().iter().enumerate() {
        println!("  [{}] {}", i + 1, path.display());
    }

    println!("\n{}", "=".repeat(80));
    println!("Successfully read d3plot file!");
}
