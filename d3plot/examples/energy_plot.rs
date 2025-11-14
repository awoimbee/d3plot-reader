//! Example: Energy analysis over time
//!
//! This example demonstrates how to extract and analyze energy data from
//! d3plot files, including kinetic energy, internal energy, and total energy
//! across all time steps.
//!
//! Usage:
//!   cargo run --example energy_plot path/to/d3plot

use d3plot::D3plot;
use std::env;

fn main() {
    // Get the file path from command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <d3plot_file>", args[0]);
        eprintln!("\nExample:");
        eprintln!("  cargo run --example energy_plot d3plot");
        std::process::exit(1);
    }

    let file_path = &args[1];

    println!("Analyzing energy data from: {}", file_path);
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

    println!("\n⚡ ENERGY ANALYSIS");
    println!("{}", "-".repeat(70));
    println!("Total time steps: {}", d3plot.num_states());

    // Collect energy data from all time steps
    let mut times = Vec::new();
    let mut kinetic_energies = Vec::new();
    let mut internal_energies = Vec::new();
    let mut total_energies = Vec::new();

    for state in d3plot.states() {
        times.push(state.time());

        if let Some(ke) = state.kinetic_energy() {
            kinetic_energies.push(ke);
        }

        if let Some(ie) = state.internal_energy() {
            internal_energies.push(ie);
        }

        if let Some(te) = state.total_energy() {
            total_energies.push(te);
        }
    }

    // Check if energy data is available
    if kinetic_energies.is_empty() {
        println!("\n⚠️  No energy data found in the d3plot file.");
        println!("The simulation may not have been configured to output energy data.");
        return;
    }

    // Calculate energy statistics
    let ke_max = kinetic_energies
        .iter()
        .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let ke_min = kinetic_energies
        .iter()
        .fold(f32::INFINITY, |a, &b| a.min(b));
    let ke_initial = kinetic_energies[0];
    let ke_final = kinetic_energies[kinetic_energies.len() - 1];

    println!("\n🔵 KINETIC ENERGY");
    println!("{}", "-".repeat(70));
    println!("Initial:  {:>15.6e}", ke_initial);
    println!("Final:    {:>15.6e}", ke_final);
    println!("Maximum:  {:>15.6e}", ke_max);
    println!("Minimum:  {:>15.6e}", ke_min);
    println!(
        "Change:   {:>15.6e} ({:+.2}%)",
        ke_final - ke_initial,
        (ke_final - ke_initial) / ke_initial * 100.0
    );

    if !internal_energies.is_empty() {
        let ie_max = internal_energies
            .iter()
            .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let ie_min = internal_energies
            .iter()
            .fold(f32::INFINITY, |a, &b| a.min(b));
        let ie_initial = internal_energies[0];
        let ie_final = internal_energies[internal_energies.len() - 1];

        println!("\n🔴 INTERNAL ENERGY");
        println!("{}", "-".repeat(70));
        println!("Initial:  {:>15.6e}", ie_initial);
        println!("Final:    {:>15.6e}", ie_final);
        println!("Maximum:  {:>15.6e}", ie_max);
        println!("Minimum:  {:>15.6e}", ie_min);
        println!(
            "Change:   {:>15.6e} ({:+.2}%)",
            ie_final - ie_initial,
            if ie_initial != 0.0 {
                (ie_final - ie_initial) / ie_initial * 100.0
            } else {
                0.0
            }
        );
    }

    if !total_energies.is_empty() {
        let te_max = total_energies
            .iter()
            .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let te_min = total_energies.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let te_initial = total_energies[0];
        let te_final = total_energies[total_energies.len() - 1];

        println!("\n🟢 TOTAL ENERGY");
        println!("{}", "-".repeat(70));
        println!("Initial:  {:>15.6e}", te_initial);
        println!("Final:    {:>15.6e}", te_final);
        println!("Maximum:  {:>15.6e}", te_max);
        println!("Minimum:  {:>15.6e}", te_min);
        println!(
            "Change:   {:>15.6e} ({:+.2}%)",
            te_final - te_initial,
            (te_final - te_initial) / te_initial * 100.0
        );

        // Energy conservation check
        let energy_drift = ((te_final - te_initial) / te_initial * 100.0).abs();
        println!("\n🎯 ENERGY CONSERVATION");
        println!("{}", "-".repeat(70));
        println!("Energy drift: {:.4}%", energy_drift);

        if energy_drift < 0.1 {
            println!("Status: ✅ Excellent conservation");
        } else if energy_drift < 1.0 {
            println!("Status: ✅ Good conservation");
        } else if energy_drift < 5.0 {
            println!("Status: ⚠️  Acceptable conservation");
        } else {
            println!("Status: ❌ Poor conservation - check simulation settings");
        }
    }

    // Print energy table
    println!("\n📊 ENERGY HISTORY TABLE");
    println!("{}", "-".repeat(70));
    println!(
        "{:>6} {:>12} {:>15} {:>15} {:>15}",
        "Step", "Time (s)", "Kinetic", "Internal", "Total"
    );
    println!("{}", "-".repeat(70));

    // Show every nth step to keep output manageable
    let step_size = if d3plot.num_states() > 20 {
        d3plot.num_states() / 20
    } else {
        1
    };

    for i in (0..d3plot.num_states()).step_by(step_size) {
        if let Some(state) = d3plot.state(i) {
            let ke = state.kinetic_energy().unwrap_or(0.0);
            let ie = state.internal_energy().unwrap_or(0.0);
            let te = state.total_energy().unwrap_or(0.0);

            println!(
                "{:6} {:12.6} {:15.6e} {:15.6e} {:15.6e}",
                i,
                state.time(),
                ke,
                ie,
                te
            );
        }
    }

    // Always show the last step if not already shown
    if (d3plot.num_states() - 1) % step_size != 0 {
        let i = d3plot.num_states() - 1;
        if let Some(state) = d3plot.state(i) {
            let ke = state.kinetic_energy().unwrap_or(0.0);
            let ie = state.internal_energy().unwrap_or(0.0);
            let te = state.total_energy().unwrap_or(0.0);

            println!(
                "{:6} {:12.6} {:15.6e} {:15.6e} {:15.6e}",
                i,
                state.time(),
                ke,
                ie,
                te
            );
        }
    }

    // ASCII plot of energy over time
    println!("\n📈 ENERGY PLOT (ASCII)");
    println!("{}", "-".repeat(70));

    if !kinetic_energies.is_empty() && !internal_energies.is_empty() {
        // Normalize energies for plotting
        let max_energy = ke_max.max(
            internal_energies
                .iter()
                .fold(f32::NEG_INFINITY, |a, &b| a.max(b)),
        );
        let plot_width = 60;
        let plot_height = 15;

        println!("Legend: K=Kinetic, I=Internal, T=Total");
        println!();

        // Simple ASCII plot
        for row in (0..plot_height).rev() {
            let threshold = max_energy * (row as f32 + 0.5) / plot_height as f32;
            print!("{:8.2e} |", threshold);

            for i in 0..plot_width.min(kinetic_energies.len()) {
                let idx = i * kinetic_energies.len() / plot_width.min(kinetic_energies.len());
                let ke = kinetic_energies[idx];
                let ie = if idx < internal_energies.len() {
                    internal_energies[idx]
                } else {
                    0.0
                };

                if ke >= threshold && ie >= threshold {
                    print!("T");
                } else if ke >= threshold {
                    print!("K");
                } else if ie >= threshold {
                    print!("I");
                } else {
                    print!(" ");
                }
            }
            println!();
        }

        print!("{:8} +", "");
        for _ in 0..plot_width.min(kinetic_energies.len()) {
            print!("-");
        }
        println!();

        print!("{:8} ", "");
        let time_final = times[times.len() - 1];
        println!(
            "0.0{:>width$}s",
            format!("{:.3}", time_final),
            width = plot_width.min(kinetic_energies.len()) - 4
        );
    }

    // Additional global variables if available
    println!("\n📋 GLOBAL VARIABLES");
    println!("{}", "-".repeat(70));

    if let Some(first_state) = d3plot.state(0) {
        let global_data = first_state.global_data();
        if global_data.len() > 2 {
            println!(
                "Additional global variables found: {}",
                global_data.len() - 2
            );
            println!("\nFirst time step values:");
            for (i, &value) in global_data.iter().enumerate().skip(2).take(5) {
                println!("  Variable {}: {:15.6e}", i + 1, value);
            }
            if global_data.len() > 7 {
                println!("  ... and {} more", global_data.len() - 7);
            }
        }
    }

    println!("\n{}", "=".repeat(70));
    println!("✅ Energy analysis complete!");
}
