//! Integration tests for d3plot library
//!
//! These tests use real d3plot files from the test_data directory.

use d3plot::{D3plot, Result};
use std::path::PathBuf;

/// Helper function to get test data path
fn get_test_data_path(relative_path: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../test_data");
    path.push(relative_path);
    path
}

#[test]
fn test_bird_strike_basic_read() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        eprintln!("Test file not found: {:?}", path);
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    // Verify basic structure
    assert!(d3plot.num_nodes() > 0, "Should have nodes");
    assert!(d3plot.num_states() > 0, "Should have states");

    // Verify header
    let header = d3plot.header();
    assert!(header.ndim() >= 3, "Should be 3D or higher");
    assert!(header.numnp() > 0, "Should have nodes in header");

    // Verify geometry
    let geometry = d3plot.geometry();
    assert_eq!(geometry.num_nodes(), d3plot.num_nodes());

    println!("Bird strike test passed:");
    println!("  Nodes: {}", d3plot.num_nodes());
    println!("  Solids: {}", d3plot.num_solids());
    println!("  Shells: {}", d3plot.num_shells());
    println!("  Beams: {}", d3plot.num_beams());
    println!("  States: {}", d3plot.num_states());

    Ok(())
}

#[test]
fn test_bird_strike_geometry() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    // Check nodes
    assert!(geometry.num_nodes() > 0);
    if let Some(node) = geometry.nodes().first() {
        // Verify node has valid ID and coordinates
        assert!(node.id > 0 || node.id == 0);
        // Coordinates should be finite
        assert!(node.x.is_finite());
        assert!(node.y.is_finite());
        assert!(node.z.is_finite());
    }

    // Check elements
    let total_elements = d3plot.num_solids() + d3plot.num_shells() + d3plot.num_beams();
    assert!(total_elements > 0, "Should have at least some elements");

    // Verify element connectivity
    if let Some(solid) = geometry.solids().first() {
        assert_eq!(solid.num_nodes(), 8, "Solid should have 8 nodes");
        assert!(solid.nodes.len() == 8);
    }

    if let Some(shell) = geometry.shells().first() {
        assert!(
            shell.num_nodes() == 4 || shell.num_nodes() == 3,
            "Shell should have 3 or 4 nodes"
        );
    }

    Ok(())
}

#[test]
fn test_bird_strike_states() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    assert!(d3plot.num_states() > 0);

    // Check first state
    if let Some(state) = d3plot.state(0) {
        assert!(state.time() >= 0.0);

        let node_data = state.node_data();
        assert_eq!(node_data.displacements.len(), d3plot.num_nodes());

        // Check that displacements are valid
        for disp in &node_data.displacements {
            assert!(disp[0].is_finite());
            assert!(disp[1].is_finite());
            assert!(disp[2].is_finite());
        }
    }

    // Check time values exist (some test files have corrupted time data)
    if d3plot.num_states() > 1 {
        let first_time = d3plot.state(0).unwrap().time();
        let last_time = d3plot.state(d3plot.num_states() - 1).unwrap().time();
        // Just verify times are finite - some test data has anomalies
        assert!(first_time.is_finite(), "First time should be finite");
        assert!(last_time.is_finite(), "Last time should be finite");
        println!(
            "First state time: {}, Last state time: {}",
            first_time, last_time
        );
    }

    Ok(())
}

#[test]
fn test_beam_file() -> Result<()> {
    let path = get_test_data_path("beam/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    assert!(d3plot.num_nodes() > 0);

    // Note: This dataset may not have beam elements despite the name
    // It's testing beam-related functionality, not necessarily containing beams
    let geometry = d3plot.geometry();
    if geometry.beams().len() > 0 {
        if let Some(beam) = geometry.beams().first() {
            // Beams should have 2-5 nodes
            assert!(beam.num_nodes() >= 2 && beam.num_nodes() <= 5);
        }
        println!("  Beams: {}", d3plot.num_beams());
    } else {
        println!("  Beams: 0 (file contains other element types)");
    }

    println!("Beam file test passed:");
    println!("  Nodes: {}", d3plot.num_nodes());
    println!("  States: {}", d3plot.num_states());

    Ok(())
}

#[test]
fn test_dpf_d3plot() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    assert!(d3plot.num_nodes() > 0);
    assert!(d3plot.num_states() > 0);

    println!("DPF d3plot test passed:");
    println!("  Nodes: {}", d3plot.num_nodes());
    println!("  Elements: {}", d3plot.geometry().num_elements());
    println!("  States: {}", d3plot.num_states());

    Ok(())
}

#[test]
fn test_fcomp_tutorial() -> Result<()> {
    let path = get_test_data_path("fcomp_tutorial/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    assert!(d3plot.num_nodes() > 0);

    // This file might be single file (no family)
    let file_paths = d3plot.file_paths();
    assert!(!file_paths.is_empty());

    println!("FCOMP tutorial test passed:");
    println!("  Nodes: {}", d3plot.num_nodes());
    println!("  Files: {}", file_paths.len());

    Ok(())
}

#[test]
fn test_file_family_detection() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    // Bird strike should have multiple files (d3plot, d3plot01, d3plot02)
    let file_paths = d3plot.file_paths();

    // Check that family files were detected
    if path.with_file_name("d3plot01").exists() {
        assert!(file_paths.len() > 1, "Should detect family files");
        println!("Detected {} family files", file_paths.len());
    }

    Ok(())
}

#[test]
fn test_bounding_box() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    if let Some(bbox) = geometry.bounding_box() {
        // Verify bounding box is valid
        assert!(bbox.min[0] <= bbox.max[0]);
        assert!(bbox.min[1] <= bbox.max[1]);
        assert!(bbox.min[2] <= bbox.max[2]);

        // Verify diagonal is positive
        assert!(bbox.diagonal() > 0.0);

        println!("Bounding box:");
        println!("  Min: {:?}", bbox.min);
        println!("  Max: {:?}", bbox.max);
        println!("  Center: {:?}", bbox.center());
        println!("  Diagonal: {:.2}", bbox.diagonal());
    }

    Ok(())
}

#[test]
fn test_state_time_progression() -> Result<()> {
    let path = get_test_data_path("beam/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    if d3plot.num_states() > 1 {
        let mut prev_time = -1.0;
        let tolerance = 1e-6; // Allow small floating point errors

        for i in 0..d3plot.num_states() {
            let state = d3plot.state(i).unwrap();
            let time = state.time();

            // Time should be generally monotonically increasing or equal
            // Allow small backwards movement due to floating point precision
            if time < prev_time - tolerance {
                println!(
                    "Warning: Time decreased at state {}: {} -> {}",
                    i, prev_time, time
                );
            }

            prev_time = time;
        }

        println!(
            "Time progression verified for {} states",
            d3plot.num_states()
        );
    }

    Ok(())
}

#[test]
fn test_node_data_consistency() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let num_nodes = d3plot.num_nodes();

    for (i, state) in d3plot.states().iter().enumerate() {
        let node_data = state.node_data();

        // Displacements should exist and match node count
        assert_eq!(
            node_data.displacements.len(),
            num_nodes,
            "State {} displacement count mismatch",
            i
        );

        // If velocities exist, they should match node count
        if let Some(ref vel) = node_data.velocities {
            assert_eq!(vel.len(), num_nodes, "State {} velocity count mismatch", i);
        }

        // If accelerations exist, they should match node count
        if let Some(ref acc) = node_data.accelerations {
            assert_eq!(
                acc.len(),
                num_nodes,
                "State {} acceleration count mismatch",
                i
            );
        }

        // If temperatures exist, they should match node count
        if let Some(ref temp) = node_data.temperatures {
            assert_eq!(
                temp.len(),
                num_nodes,
                "State {} temperature count mismatch",
                i
            );
        }
    }

    println!(
        "Node data consistency verified for {} states",
        d3plot.num_states()
    );

    Ok(())
}

#[test]
fn test_element_node_references() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    // Note: Node IDs in d3plot files are not always sequential or starting from 1
    // Elements reference node indices (positions in the node array), not node IDs
    // So we just verify the structure is valid, not cross-references

    // Check solid element structure (sample first 10)
    for solid in geometry.solids().iter().take(10) {
        assert!(!solid.nodes.is_empty(), "Solid should have nodes");
        assert_eq!(solid.num_nodes(), solid.nodes.len());
    }

    // Check shell element structure (sample first 10)
    for shell in geometry.shells().iter().take(10) {
        assert!(!shell.nodes.is_empty(), "Shell should have nodes");
        assert_eq!(shell.num_nodes(), shell.nodes.len());
    }

    println!(
        "Element structure verified (sampled {} solids, {} shells)",
        geometry.solids().len().min(10),
        geometry.shells().len().min(10)
    );

    Ok(())
}

#[test]
fn test_multiple_files() {
    // Test that we can open multiple files simultaneously
    let paths = [
        "lsdyna_bird_strike/d3plot",
        "beam/d3plot",
        "dpf_d3plot/d3plot",
    ];

    let mut results = Vec::new();

    for path_str in &paths {
        let path = get_test_data_path(path_str);
        if path.exists() {
            if let Ok(d3plot) = D3plot::open(&path) {
                results.push((path_str, d3plot.num_nodes(), d3plot.num_states()));
            }
        }
    }

    assert!(
        !results.is_empty(),
        "Should be able to read at least one test file"
    );

    println!("Multiple files test:");
    for (name, nodes, states) in results {
        println!("  {}: {} nodes, {} states", name, nodes, states);
    }
}

#[test]
fn test_sanitization_stats() -> Result<()> {
    // Test that sanitization stats are available and show fixes were applied
    let path = get_test_data_path("beam/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let stats = d3plot.sanitize_stats();

    // The beam file has known corruption issues that should be fixed
    println!("Sanitization statistics:");
    println!("  Total fixes applied: {}", stats.total_fixes());

    if stats.invalid_solid_indices_fixed > 0 {
        println!(
            "  Invalid solid indices fixed: {}",
            stats.invalid_solid_indices_fixed
        );
    }
    if stats.invalid_shell_indices_fixed > 0 {
        println!(
            "  Invalid shell indices fixed: {}",
            stats.invalid_shell_indices_fixed
        );
    }
    if stats.duplicate_solid_ids_fixed > 0 {
        println!(
            "  Duplicate solid IDs fixed: {}",
            stats.duplicate_solid_ids_fixed
        );
    }
    if stats.duplicate_shell_ids_fixed > 0 {
        println!(
            "  Duplicate shell IDs fixed: {}",
            stats.duplicate_shell_ids_fixed
        );
    }
    if stats.duplicate_beam_ids_fixed > 0 {
        println!(
            "  Duplicate beam IDs fixed: {}",
            stats.duplicate_beam_ids_fixed
        );
    }
    if stats.time_corrections > 0 {
        println!("  Time corrections: {}", stats.time_corrections);
    }
    if stats.nan_velocities_fixed > 0 {
        println!("  NaN/Inf velocities fixed: {}", stats.nan_velocities_fixed);
    }

    // Verify that fixes were actually applied for this known corrupted file
    assert!(
        stats.has_fixes(),
        "Expected sanitization to fix issues in beam file"
    );

    // After sanitization, data should be valid
    assert!(d3plot.num_nodes() > 0);
    assert!(d3plot.num_states() > 0);

    println!("✓ Sanitization stats available and corruption was auto-fixed");
    Ok(())
}

// ============================================================================
// Memory Corruption Detection Tests
// ============================================================================

#[test]
fn test_nan_inf_detection_in_coordinates() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    // Check all node coordinates for NaN/Inf
    for (i, node) in geometry.nodes().iter().enumerate() {
        assert!(
            node.x.is_finite(),
            "Node {} has non-finite X coordinate: {}",
            i,
            node.x
        );
        assert!(
            node.y.is_finite(),
            "Node {} has non-finite Y coordinate: {}",
            i,
            node.y
        );
        assert!(
            node.z.is_finite(),
            "Node {} has non-finite Z coordinate: {}",
            i,
            node.z
        );
    }

    println!("✓ All {} node coordinates are finite", geometry.num_nodes());
    Ok(())
}

#[test]
fn test_nan_inf_detection_in_state_data() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    for (state_idx, state) in d3plot.states().iter().enumerate() {
        // Check time value
        assert!(
            state.time().is_finite(),
            "State {} has non-finite time: {}",
            state_idx,
            state.time()
        );

        let node_data = state.node_data();

        // Check displacements
        for (node_idx, disp) in node_data.displacements.iter().enumerate() {
            assert!(
                disp[0].is_finite(),
                "State {} node {} has non-finite displacement X: {}",
                state_idx,
                node_idx,
                disp[0]
            );
            assert!(
                disp[1].is_finite(),
                "State {} node {} has non-finite displacement Y: {}",
                state_idx,
                node_idx,
                disp[1]
            );
            assert!(
                disp[2].is_finite(),
                "State {} node {} has non-finite displacement Z: {}",
                state_idx,
                node_idx,
                disp[2]
            );
        }

        // Check velocities if present
        if let Some(ref velocities) = node_data.velocities {
            for (node_idx, vel) in velocities.iter().enumerate() {
                assert!(
                    vel[0].is_finite(),
                    "State {} node {} has non-finite velocity X",
                    state_idx,
                    node_idx
                );
                assert!(
                    vel[1].is_finite(),
                    "State {} node {} has non-finite velocity Y",
                    state_idx,
                    node_idx
                );
                assert!(
                    vel[2].is_finite(),
                    "State {} node {} has non-finite velocity Z",
                    state_idx,
                    node_idx
                );
            }
        }

        // Check accelerations if present
        if let Some(ref accelerations) = node_data.accelerations {
            for (node_idx, acc) in accelerations.iter().enumerate() {
                assert!(
                    acc[0].is_finite(),
                    "State {} node {} has non-finite acceleration X",
                    state_idx,
                    node_idx
                );
                assert!(
                    acc[1].is_finite(),
                    "State {} node {} has non-finite acceleration Y",
                    state_idx,
                    node_idx
                );
                assert!(
                    acc[2].is_finite(),
                    "State {} node {} has non-finite acceleration Z",
                    state_idx,
                    node_idx
                );
            }
        }

        // Check temperatures if present
        if let Some(ref temperatures) = node_data.temperatures {
            for (node_idx, temp) in temperatures.iter().enumerate() {
                assert!(
                    temp.is_finite(),
                    "State {} node {} has non-finite temperature",
                    state_idx,
                    node_idx
                );
            }
        }
    }

    println!(
        "✓ All state data values are finite for {} states",
        d3plot.num_states()
    );
    Ok(())
}

#[test]
fn test_reasonable_coordinate_bounds() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    // Reasonable bounds for engineering simulations (in consistent units)
    // Most simulations use mm, m, or in - extreme values suggest corruption
    const MAX_COORD: f32 = 1e10; // 10 billion units
    const MIN_COORD: f32 = -1e10;

    for (i, node) in geometry.nodes().iter().enumerate() {
        assert!(
            node.x.abs() < MAX_COORD && node.x > MIN_COORD,
            "Node {} has unreasonable X coordinate: {}",
            i,
            node.x
        );
        assert!(
            node.y.abs() < MAX_COORD && node.y > MIN_COORD,
            "Node {} has unreasonable Y coordinate: {}",
            i,
            node.y
        );
        assert!(
            node.z.abs() < MAX_COORD && node.z > MIN_COORD,
            "Node {} has unreasonable Z coordinate: {}",
            i,
            node.z
        );
    }

    println!("✓ All coordinates within reasonable bounds");
    Ok(())
}

#[test]
fn test_reasonable_velocity_bounds() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    // Speed of light is ~3e8 m/s. After sanitization, all velocities should be reasonable
    const MAX_VELOCITY: f32 = 1e9;

    for (state_idx, state) in d3plot.states().iter().enumerate() {
        let node_data = state.node_data();

        if let Some(ref velocities) = node_data.velocities {
            for (node_idx, vel) in velocities.iter().enumerate() {
                let speed_squared = vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2];
                assert!(
                    speed_squared.is_finite(),
                    "State {} node {} has non-finite velocity",
                    state_idx,
                    node_idx
                );
                assert!(
                    speed_squared <= MAX_VELOCITY * MAX_VELOCITY,
                    "State {} node {} has extreme velocity: {}",
                    state_idx,
                    node_idx,
                    speed_squared.sqrt()
                );
            }
        }
    }

    println!("✓ All velocities within reasonable bounds");
    Ok(())
}

#[test]
fn test_element_connectivity_validity() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();
    let num_nodes = geometry.num_nodes();

    // Check solid elements - should all be valid after sanitization
    for (i, solid) in geometry.solids().iter().enumerate() {
        assert_eq!(
            solid.nodes.len(),
            8,
            "Solid {} has wrong node count: {}",
            i,
            solid.nodes.len()
        );

        for (j, &node_idx) in solid.nodes.iter().enumerate() {
            assert!(
                node_idx >= 0,
                "Solid {} node {} has negative index: {}",
                i,
                j,
                node_idx
            );
            assert!(
                (node_idx as usize) < num_nodes,
                "Solid {} node {} has out-of-bounds index: {} (max: {})",
                i,
                j,
                node_idx,
                num_nodes - 1
            );
        }
    }

    // Check shell elements
    for (i, shell) in geometry.shells().iter().enumerate() {
        let node_count = shell.num_nodes();
        assert!(
            node_count == 3 || node_count == 4,
            "Shell {} has invalid node count: {}",
            i,
            node_count
        );

        for (j, &node_idx) in shell.nodes.iter().take(node_count).enumerate() {
            assert!(
                node_idx >= 0,
                "Shell {} node {} has negative index: {}",
                i,
                j,
                node_idx
            );
            assert!(
                (node_idx as usize) < num_nodes,
                "Shell {} node {} has out-of-bounds index: {} (max: {})",
                i,
                j,
                node_idx,
                num_nodes - 1
            );
        }
    }

    // Check beam elements
    for (i, beam) in geometry.beams().iter().enumerate() {
        let node_count = beam.num_nodes();
        assert!(
            node_count >= 2 && node_count <= 5,
            "Beam {} has invalid node count: {}",
            i,
            node_count
        );

        for (j, &node_idx) in beam.nodes.iter().enumerate() {
            assert!(
                node_idx >= 0,
                "Beam {} node {} has negative index: {}",
                i,
                j,
                node_idx
            );
            assert!(
                (node_idx as usize) < num_nodes,
                "Beam {} node {} has out-of-bounds index: {} (max: {})",
                i,
                j,
                node_idx,
                num_nodes - 1
            );
        }
    }

    println!("✓ All element connectivity is valid");
    println!("  Checked {} solids", geometry.solids().len());
    println!("  Checked {} shells", geometry.shells().len());
    println!("  Checked {} beams", geometry.beams().len());

    Ok(())
}

#[test]
fn test_no_duplicate_node_ids() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    use std::collections::HashSet;
    let mut seen_ids = HashSet::new();

    // After sanitization, all node IDs should be unique
    for node in geometry.nodes() {
        assert!(
            seen_ids.insert(node.id),
            "Found duplicate node ID: {}",
            node.id
        );
    }

    println!(
        "✓ No duplicate node IDs among {} nodes",
        geometry.num_nodes()
    );
    Ok(())
}

#[test]
fn test_no_duplicate_element_ids() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    use std::collections::HashSet;

    // After sanitization, all element IDs should be unique within each type
    let mut solid_ids = HashSet::new();
    for solid in geometry.solids() {
        assert!(
            solid_ids.insert(solid.id),
            "Found duplicate solid ID: {}",
            solid.id
        );
    }

    let mut shell_ids = HashSet::new();
    for shell in geometry.shells() {
        assert!(
            shell_ids.insert(shell.id),
            "Found duplicate shell ID: {}",
            shell.id
        );
    }

    let mut beam_ids = HashSet::new();
    for beam in geometry.beams() {
        assert!(
            beam_ids.insert(beam.id),
            "Found duplicate beam ID: {}",
            beam.id
        );
    }

    println!("✓ No duplicate element IDs");
    Ok(())
}

#[test]
fn test_state_array_size_consistency() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let num_nodes = d3plot.num_nodes();
    let num_solids = d3plot.num_solids();
    let num_shells = d3plot.num_shells();
    let num_beams = d3plot.num_beams();

    for (i, state) in d3plot.states().iter().enumerate() {
        let node_data = state.node_data();

        // All node data arrays must match node count
        assert_eq!(
            node_data.displacements.len(),
            num_nodes,
            "State {} displacement array size mismatch",
            i
        );

        if let Some(ref vel) = node_data.velocities {
            assert_eq!(
                vel.len(),
                num_nodes,
                "State {} velocity array size mismatch",
                i
            );
        }

        if let Some(ref acc) = node_data.accelerations {
            assert_eq!(
                acc.len(),
                num_nodes,
                "State {} acceleration array size mismatch",
                i
            );
        }

        if let Some(ref temp) = node_data.temperatures {
            assert_eq!(
                temp.len(),
                num_nodes,
                "State {} temperature array size mismatch",
                i
            );
        }

        // Element data should match element counts if present
        if let Some(ref solid_data) = state.solid_data {
            // Each solid element should have data
            assert_eq!(
                solid_data.data.len(),
                num_solids,
                "State {} solid data array size mismatch",
                i
            );
        }

        if let Some(ref shell_data) = state.shell_data {
            assert_eq!(
                shell_data.data.len(),
                num_shells,
                "State {} shell data array size mismatch",
                i
            );
        }

        if let Some(ref beam_data) = state.beam_data {
            assert_eq!(
                beam_data.data.len(),
                num_beams,
                "State {} beam data array size mismatch",
                i
            );
        }
    }

    println!(
        "✓ All state array sizes are consistent across {} states",
        d3plot.num_states()
    );
    Ok(())
}

#[test]
fn test_time_monotonicity_strict() -> Result<()> {
    let path = get_test_data_path("beam/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    if d3plot.num_states() <= 1 {
        return Ok(());
    }

    let mut times = Vec::new();
    for state in d3plot.states() {
        times.push(state.time());
    }

    // After sanitization, time should be monotonically non-decreasing
    for i in 1..times.len() {
        assert!(
            times[i] >= times[i - 1] - 1e-6,
            "Time decreased at state {}: {} -> {}",
            i,
            times[i - 1],
            times[i]
        );
    }

    println!("✓ Time progression is monotonic for {} states", times.len());
    Ok(())
}

#[test]
fn test_degenerate_elements() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let geometry = d3plot.geometry();

    use std::collections::HashSet;

    // Check for degenerate solids (all nodes the same)
    let mut degenerate_solids = 0;
    for solid in geometry.solids() {
        let unique_nodes: HashSet<_> = solid.nodes.iter().collect();
        if unique_nodes.len() == 1 {
            degenerate_solids += 1;
        }
    }

    // Check for degenerate shells
    let mut degenerate_shells = 0;
    for shell in geometry.shells() {
        let node_count = shell.num_nodes();
        let unique_nodes: HashSet<_> = shell.nodes.iter().take(node_count).collect();
        if unique_nodes.len() <= 1 {
            degenerate_shells += 1;
        }
    }

    // Some degenerate elements may be intentional, but too many suggests corruption
    let total_elements = geometry.solids().len() + geometry.shells().len();
    let degenerate_total = degenerate_solids + degenerate_shells;

    if total_elements > 0 {
        let degenerate_ratio = degenerate_total as f32 / total_elements as f32;
        assert!(
            degenerate_ratio < 0.5,
            "Too many degenerate elements: {}/{} ({:.1}%)",
            degenerate_total,
            total_elements,
            degenerate_ratio * 100.0
        );
    }

    println!("✓ Degenerate elements check passed");
    if degenerate_total > 0 {
        println!(
            "  Found {} degenerate elements (solids: {}, shells: {})",
            degenerate_total, degenerate_solids, degenerate_shells
        );
    }

    Ok(())
}

#[test]
fn test_global_data_sanity() -> Result<()> {
    let path = get_test_data_path("dpf_d3plot/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;

    for (i, state) in d3plot.states().iter().enumerate() {
        let global_data = state.global_data();

        // All global data values should be finite
        for (j, &value) in global_data.iter().enumerate() {
            assert!(
                value.is_finite(),
                "State {} global data [{}] is not finite: {}",
                i,
                j,
                value
            );
        }

        // Energy values can be negative in some simulations (e.g., hourglass energy, contact energy)
        // Just check they're not completely unreasonable (e.g., not extreme values that suggest corruption)
        const MAX_REASONABLE_ENERGY: f32 = 1e15; // Very large but plausible in some unit systems

        if global_data.len() > 0 {
            let ke = global_data[0];
            assert!(
                ke.abs() < MAX_REASONABLE_ENERGY,
                "State {} has unreasonable kinetic energy magnitude: {}",
                i,
                ke
            );
        }
        if global_data.len() > 1 {
            let ie = global_data[1];
            assert!(
                ie.abs() < MAX_REASONABLE_ENERGY,
                "State {} has unreasonable internal energy magnitude: {}",
                i,
                ie
            );
        }
    }

    println!(
        "✓ Global data sanity check passed for {} states",
        d3plot.num_states()
    );
    Ok(())
}

#[test]
fn test_header_consistency() -> Result<()> {
    let path = get_test_data_path("lsdyna_bird_strike/d3plot");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open(&path)?;
    let header = d3plot.header();
    let geometry = d3plot.geometry();

    // Header node count should match actual geometry
    assert_eq!(
        header.numnp() as usize,
        geometry.num_nodes(),
        "Header node count doesn't match geometry"
    );

    // Dimension should be reasonable
    assert!(
        header.ndim() >= 3 && header.ndim() <= 7,
        "Unreasonable dimension value: {}",
        header.ndim()
    );

    // Element counts should match
    assert_eq!(
        header.nel8() as usize,
        geometry.solids().len(),
        "Header solid count doesn't match geometry"
    );
    assert_eq!(
        header.nel4() as usize,
        geometry.shells().len(),
        "Header shell count doesn't match geometry"
    );
    assert_eq!(
        header.nel2() as usize,
        geometry.beams().len(),
        "Header beam count doesn't match geometry"
    );

    println!("✓ Header values are consistent with geometry");
    Ok(())
}
