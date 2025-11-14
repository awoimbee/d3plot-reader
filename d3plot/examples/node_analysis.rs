//! Example: Node displacement analysis
//!
//! This example demonstrates how to analyze node displacements across time steps,
//! including finding maximum displacements and tracking specific nodes over time.
//!
//! Usage:
//!   cargo run --example node_analysis path/to/d3plot

use d3plot::D3plot;
use std::env;

fn main() {
    // Get the file path from command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <d3plot_file>", args[0]);
        eprintln!("\nExample:");
        eprintln!("  cargo run --example node_analysis d3plot");
        std::process::exit(1);
    }

    let file_path = &args[1];

    println!("Analyzing node displacements from: {}", file_path);
    println!("{}", "=".repeat(70));

    // Open the d3plot file
    let d3plot = match D3plot::open(file_path) {
        Ok(d3plot) => d3plot,
        Err(e) => {
            eprintln!("Error reading d3plot file: {}", e);
            std::process::exit(1);
        }
    };

    if d3plot.num_states() == 0 {
        println!("No time steps found in the file.");
        return;
    }

    let num_nodes = d3plot.num_nodes();
    println!("\n📊 DISPLACEMENT ANALYSIS");
    println!("{}", "-".repeat(70));
    println!("Total nodes: {}", num_nodes);
    println!("Total time steps: {}", d3plot.num_states());

    // Analyze first time step
    if let Some(first_state) = d3plot.state(0) {
        println!("\n⏱️  First Time Step (t = {:.6} s)", first_state.time());
        println!("{}", "-".repeat(70));

        let node_data = first_state.node_data();

        // Find maximum displacement
        let mut max_displacement = 0.0_f32;
        let mut max_node_index = 0;

        for (i, &[dx, dy, dz]) in node_data.displacements.iter().enumerate() {
            let magnitude = (dx * dx + dy * dy + dz * dz).sqrt();
            if magnitude > max_displacement {
                max_displacement = magnitude;
                max_node_index = i;
            }
        }

        println!("Maximum displacement magnitude: {:.6}", max_displacement);
        println!("Node with max displacement: {}", max_node_index);
        if let Some(disp) = node_data.displacement(max_node_index) {
            println!(
                "  Displacement: [{:.6}, {:.6}, {:.6}]",
                disp[0], disp[1], disp[2]
            );
        }

        // Show sample of first 5 nodes
        println!("\nSample displacements (first 5 nodes):");
        for i in 0..5.min(num_nodes) {
            if let Some(disp) = node_data.displacement(i) {
                let magnitude = (disp[0] * disp[0] + disp[1] * disp[1] + disp[2] * disp[2]).sqrt();
                println!(
                    "  Node {:4}: [{:>10.6}, {:>10.6}, {:>10.6}] | magnitude: {:.6}",
                    i, disp[0], disp[1], disp[2], magnitude
                );
            }
        }

        // Velocity information if available
        if node_data.has_velocities() {
            println!("\n🚀 Velocity data available");
            let mut max_velocity = 0.0_f32;
            let mut max_vel_node = 0;

            for i in 0..num_nodes {
                if let Some([vx, vy, vz]) = node_data.velocity(i) {
                    let magnitude = (vx * vx + vy * vy + vz * vz).sqrt();
                    if magnitude > max_velocity {
                        max_velocity = magnitude;
                        max_vel_node = i;
                    }
                }
            }

            println!("Maximum velocity magnitude: {:.6}", max_velocity);
            println!("Node with max velocity: {}", max_vel_node);
        }

        // Acceleration information if available
        if node_data.has_accelerations() {
            println!("\n📈 Acceleration data available");
            let mut max_acceleration = 0.0_f32;
            let mut max_acc_node = 0;

            for i in 0..num_nodes {
                if let Some([ax, ay, az]) = node_data.acceleration(i) {
                    let magnitude = (ax * ax + ay * ay + az * az).sqrt();
                    if magnitude > max_acceleration {
                        max_acceleration = magnitude;
                        max_acc_node = i;
                    }
                }
            }

            println!("Maximum acceleration magnitude: {:.6}", max_acceleration);
            println!("Node with max acceleration: {}", max_acc_node);
        }

        // Temperature information if available
        if node_data.has_temperatures() {
            println!("\n🌡️  Temperature data available");
            if let Some(temps) = &node_data.temperatures {
                let max_temp = temps.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                let min_temp = temps.iter().fold(f32::INFINITY, |a, &b| a.min(b));
                println!("Temperature range: {:.2} to {:.2}", min_temp, max_temp);
            }
        }
    }

    // Analyze last time step
    if d3plot.num_states() > 1 {
        if let Some(last_state) = d3plot.state(d3plot.num_states() - 1) {
            println!("\n⏱️  Last Time Step (t = {:.6} s)", last_state.time());
            println!("{}", "-".repeat(70));

            let node_data = last_state.node_data();

            // Find maximum displacement
            let mut max_displacement = 0.0_f32;
            let mut max_node_index = 0;

            for (i, &[dx, dy, dz]) in node_data.displacements.iter().enumerate() {
                let magnitude = (dx * dx + dy * dy + dz * dz).sqrt();
                if magnitude > max_displacement {
                    max_displacement = magnitude;
                    max_node_index = i;
                }
            }

            println!("Maximum displacement magnitude: {:.6}", max_displacement);
            println!("Node with max displacement: {}", max_node_index);
            if let Some(disp) = node_data.displacement(max_node_index) {
                println!(
                    "  Displacement: [{:.6}, {:.6}, {:.6}]",
                    disp[0], disp[1], disp[2]
                );
            }
        }
    }

    // Track a specific node through time (node 0 as example)
    if num_nodes > 0 {
        let tracked_node = 0;
        println!("\n📍 Node {} Displacement History", tracked_node);
        println!("{}", "-".repeat(70));

        println!(
            "{:>6} {:>12} {:>12} {:>12} {:>12}",
            "Step", "Time (s)", "X", "Y", "Z"
        );
        println!("{}", "-".repeat(70));

        // Show every 10th step or all if less than 20
        let step_size = if d3plot.num_states() > 20 {
            d3plot.num_states() / 10
        } else {
            1
        };

        for i in (0..d3plot.num_states()).step_by(step_size) {
            if let Some(state) = d3plot.state(i) {
                if let Some(disp) = state.node_data().displacement(tracked_node) {
                    println!(
                        "{:6} {:12.6} {:12.6} {:12.6} {:12.6}",
                        i,
                        state.time(),
                        disp[0],
                        disp[1],
                        disp[2]
                    );
                }
            }
        }

        // Always show the last step if not already shown
        if (d3plot.num_states() - 1) % step_size != 0 {
            if let Some(state) = d3plot.state(d3plot.num_states() - 1) {
                if let Some(disp) = state.node_data().displacement(tracked_node) {
                    println!(
                        "{:6} {:12.6} {:12.6} {:12.6} {:12.6}",
                        d3plot.num_states() - 1,
                        state.time(),
                        disp[0],
                        disp[1],
                        disp[2]
                    );
                }
            }
        }
    }

    // Calculate displacement statistics across all time steps
    println!("\n📊 OVERALL DISPLACEMENT STATISTICS");
    println!("{}", "-".repeat(70));

    let mut max_disp_overall = 0.0_f32;
    let mut max_disp_time = 0.0_f32;
    let mut max_disp_node = 0;

    for state in d3plot.states() {
        for (i, &[dx, dy, dz]) in state.node_data().displacements.iter().enumerate() {
            let magnitude = (dx * dx + dy * dy + dz * dz).sqrt();
            if magnitude > max_disp_overall {
                max_disp_overall = magnitude;
                max_disp_time = state.time();
                max_disp_node = i;
            }
        }
    }

    println!("Maximum displacement (all time): {:.6}", max_disp_overall);
    println!("  Occurred at node: {}", max_disp_node);
    println!("  Occurred at time: {:.6} s", max_disp_time);

    println!("\n{}", "=".repeat(70));
    println!("✅ Node analysis complete!");
}
