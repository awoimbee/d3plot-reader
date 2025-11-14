//! Basic example of reading a d3plot file
//!
//! This example demonstrates the most basic usage of the d3plot library:
//! opening a file and reading its header and geometry information.
//!
//! Usage:
//!   cargo run --example basic_read path/to/d3plot

use d3plot::D3plot;
use std::env;

fn main() {
    // Get the file path from command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <d3plot_file>", args[0]);
        eprintln!("\nExample:");
        eprintln!("  cargo run --example basic_read d3plot");
        std::process::exit(1);
    }

    let file_path = &args[1];

    println!("Reading d3plot file: {}", file_path);
    println!("{}", "=".repeat(60));

    // Open and read the d3plot file
    let d3plot = match D3plot::open(file_path) {
        Ok(d3plot) => d3plot,
        Err(e) => {
            eprintln!("Error reading d3plot file: {}", e);
            std::process::exit(1);
        }
    };

    // Print header information
    println!("\n📄 SIMULATION INFO");
    println!("{}", "-".repeat(60));
    println!("Title: {}", d3plot.title());

    // Print geometry statistics
    println!("\n🔷 GEOMETRY");
    println!("{}", "-".repeat(60));
    println!("Nodes:              {:>10}", d3plot.num_nodes());
    println!("Solid elements:     {:>10}", d3plot.num_solids());
    println!("Shell elements:     {:>10}", d3plot.num_shells());
    println!("Beam elements:      {:>10}", d3plot.num_beams());
    println!("{}", "-".repeat(60));
    println!(
        "Total elements:     {:>10}",
        d3plot.num_solids() + d3plot.num_shells() + d3plot.num_beams()
    );

    // Print bounding box if available
    if let Some(bbox) = d3plot.geometry().bounding_box() {
        println!("\n📦 BOUNDING BOX");
        println!("{}", "-".repeat(60));
        println!(
            "Min: [{:>10.3}, {:>10.3}, {:>10.3}]",
            bbox.min[0], bbox.min[1], bbox.min[2]
        );
        println!(
            "Max: [{:>10.3}, {:>10.3}, {:>10.3}]",
            bbox.max[0], bbox.max[1], bbox.max[2]
        );
        let center = bbox.center();
        println!(
            "Center: [{:>10.3}, {:>10.3}, {:>10.3}]",
            center[0], center[1], center[2]
        );
        let size = bbox.size();
        println!(
            "Size: [{:>10.3}, {:>10.3}, {:>10.3}]",
            size[0], size[1], size[2]
        );
        println!("Diagonal length: {:>10.3}", bbox.diagonal());
    }

    // Print time step information
    println!("\n⏱️  TIME STEPS");
    println!("{}", "-".repeat(60));
    println!("Number of states:   {:>10}", d3plot.num_states());

    if d3plot.num_states() > 0 {
        if let Some(first_state) = d3plot.state(0) {
            println!("First time:         {:>10.6} s", first_state.time());
        }
        if let Some(last_state) = d3plot.state(d3plot.num_states() - 1) {
            println!("Last time:          {:>10.6} s", last_state.time());
        }

        if d3plot.num_states() > 1 {
            let first_time = d3plot.state(0).map(|s| s.time()).unwrap_or(0.0);
            let last_time = d3plot
                .state(d3plot.num_states() - 1)
                .map(|s| s.time())
                .unwrap_or(0.0);
            let avg_dt = (last_time - first_time) / (d3plot.num_states() - 1) as f32;
            println!("Average time step:  {:>10.6} s", avg_dt);
            println!("Total duration:     {:>10.6} s", last_time - first_time);
        }
    }

    // Print file information
    println!("\n📁 FILES");
    println!("{}", "-".repeat(60));
    for (i, path) in d3plot.file_paths().iter().enumerate() {
        println!("[{}] {}", i + 1, path.display());
    }

    println!("\n{}", "=".repeat(60));
    println!("✅ Successfully read d3plot file!");
}
