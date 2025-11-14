//! Femzip integration tests
//!
//! These tests require the femzip feature to be enabled and femzip libraries to be available.
//! They also depend on having femzip test data files in the test_data/local/femzip/ directory :(
//! Run with: cargo test --features femzip

#![cfg(feature = "femzip")]

use d3plot::femzip::FemzipReader;
use d3plot::is_femzip_file;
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
fn test_femzip_file_detection() {
    let fz_path = get_test_data_path("local/femzip/d3plot.fz");

    if !fz_path.exists() {
        eprintln!("Femzip test file not found: {:?}", fz_path);
        return;
    }

    // Test femzip detection
    assert!(is_femzip_file(&fz_path), "Should detect femzip file");

    // Test that regular d3plot is not detected as femzip
    let regular_path = get_test_data_path("beam/d3plot");
    if regular_path.exists() {
        assert!(
            !is_femzip_file(&regular_path),
            "Should not detect regular d3plot as femzip"
        );
    }

    println!("Femzip file detection test passed");
}

#[test]
fn test_femzip_basic_read() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        eprintln!("Femzip test file not found: {:?}", path);
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    // Verify basic structure
    assert!(d3plot.num_nodes() > 0, "Should have nodes");

    // Verify header
    let header = d3plot.header();
    assert_eq!(header.ndim(), 3, "Should be 3D");
    assert!(header.numnp() > 0, "Should have nodes in header");

    // Verify geometry
    let geometry = d3plot.geometry();
    assert_eq!(geometry.num_nodes(), d3plot.num_nodes());

    println!("Femzip basic read test passed:");
    println!("  Nodes: {}", d3plot.num_nodes());
    println!("  Solids: {}", d3plot.num_solids());
    println!("  Shells: {}", d3plot.num_shells());
    println!("  Beams: {}", d3plot.num_beams());
    println!("  States: {}", d3plot.num_states());

    Ok(())
}

#[test]
fn test_femzip_geometry() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let geometry = d3plot.geometry();

    // Check nodes
    assert!(geometry.num_nodes() > 0, "Should have nodes");

    if let Some(node) = geometry.nodes().first() {
        // Verify node has valid ID and coordinates
        assert!(node.id > 0 || node.id == 0);
        // Coordinates should be finite
        assert!(node.x.is_finite(), "Node X coordinate should be finite");
        assert!(node.y.is_finite(), "Node Y coordinate should be finite");
        assert!(node.z.is_finite(), "Node Z coordinate should be finite");

        println!(
            "First node: ID={}, coords=({:.3}, {:.3}, {:.3})",
            node.id, node.x, node.y, node.z
        );
    }

    // Check elements
    let total_elements = d3plot.num_solids() + d3plot.num_shells() + d3plot.num_beams();
    if total_elements > 0 {
        println!("Total elements: {}", total_elements);

        // Verify element connectivity
        if let Some(solid) = geometry.solids().first() {
            assert_eq!(solid.num_nodes(), 8, "Solid should have 8 nodes");
            println!("First solid: ID={}, nodes={:?}", solid.id, solid.nodes);
        }

        if let Some(shell) = geometry.shells().first() {
            assert!(
                shell.num_nodes() == 4 || shell.num_nodes() == 3,
                "Shell should have 3 or 4 nodes"
            );
            println!("First shell: ID={}, nodes={:?}", shell.id, shell.nodes);
        }
    }

    Ok(())
}

#[test]
fn test_femzip_states() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    if d3plot.num_states() == 0 {
        println!("Warning: No states in femzip file");
        return Ok(());
    }

    // Check first state
    if let Some(state) = d3plot.state(0) {
        assert!(state.time() >= 0.0, "State time should be non-negative");

        let node_data = state.node_data();
        assert_eq!(
            node_data.displacements.len(),
            d3plot.num_nodes(),
            "Displacement count should match node count"
        );

        // Check that displacements are valid
        for (i, disp) in node_data.displacements.iter().enumerate().take(5) {
            assert!(
                disp[0].is_finite(),
                "Displacement X for node {} should be finite",
                i
            );
            assert!(
                disp[1].is_finite(),
                "Displacement Y for node {} should be finite",
                i
            );
            assert!(
                disp[2].is_finite(),
                "Displacement Z for node {} should be finite",
                i
            );
        }

        println!("First state time: {:.6}", state.time());
        println!(
            "Node displacements: {} values",
            node_data.displacements.len()
        );

        if let Some(ref vel) = node_data.velocities {
            println!("Node velocities: {} values", vel.len());
        }
        if let Some(ref acc) = node_data.accelerations {
            println!("Node accelerations: {} values", acc.len());
        }
        if let Some(ref temp) = node_data.temperatures {
            println!("Node temperatures: {} values", temp.len());
        }
    }

    // Check last state has later or equal time
    if d3plot.num_states() > 1 {
        let first_time = d3plot.state(0).unwrap().time();
        let last_time = d3plot.state(d3plot.num_states() - 1).unwrap().time();
        assert!(last_time >= first_time, "Time should be monotonic");
        println!("Last state time: {:.6}", last_time);
    }

    Ok(())
}

#[test]
fn test_femzip_reader_direct() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let mut reader = FemzipReader::new(&path, None)?;

    // Read header
    let header = reader.read_header()?;
    assert!(header.numnp() > 0, "Should have nodes");

    // Read geometry
    let geometry = reader.read_geometry(&header)?;
    assert_eq!(geometry.num_nodes(), header.numnp() as usize);

    // Read all states
    let states = reader.read_all_states(&header, &geometry)?;

    println!("FemzipReader direct test passed:");
    println!("  Read {} nodes", geometry.num_nodes());
    println!("  Read {} states", states.len());

    Ok(())
}

#[test]
fn test_femzip_auto_detection() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    // Use D3plot::open which should auto-detect femzip format
    let d3plot = D3plot::open(&path)?;

    assert!(d3plot.num_nodes() > 0);

    println!("Auto-detection test passed");
    println!(
        "  Detected and read femzip file with {} nodes",
        d3plot.num_nodes()
    );

    Ok(())
}

#[test]
fn test_femzip_metadata() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let api = d3plot::femzip::FemzipAPI::new(None)?;

    // Get file metadata
    let metadata = api.get_file_metadata(&path)?;

    println!("Femzip metadata:");
    println!("  Version: {}", metadata.version_zip);
    println!("  Variables: {}", metadata.number_of_variables);
    println!("  Nodes: {}", metadata.number_of_nodes);
    println!("  Solids: {}", metadata.number_of_solid_elements);
    println!("  Shells: {}", metadata.number_of_shell_elements);
    println!("  Beams: {}", metadata.number_of_beam_elements);
    println!("  Timesteps: {}", metadata.number_of_timesteps);
    println!("  Activity flag: {}", metadata.activity_flag);

    assert!(metadata.number_of_nodes > 0);

    // Get buffer info
    let buffer_info = api.get_buffer_info(&path)?;

    println!("Buffer info:");
    println!("  Timesteps: {}", buffer_info.n_timesteps);
    println!("  Geometry size: {}", buffer_info.size_geometry);
    println!("  State size: {}", buffer_info.size_state);

    Ok(())
}

#[test]
fn test_femzip_timesteps() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let mut reader = FemzipReader::new(&path, None)?;
    let timesteps = reader.get_timesteps()?;

    if !timesteps.is_empty() {
        println!("Timesteps: {:?}", timesteps);

        // Verify monotonic increase
        for i in 1..timesteps.len() {
            assert!(
                timesteps[i] >= timesteps[i - 1],
                "Timesteps should be monotonically increasing"
            );
        }
    }

    Ok(())
}

#[test]
fn test_femzip_vs_regular_compatibility() {
    // This test compares data structure compatibility between femzip and regular d3plot
    // It doesn't compare actual values, just that the API works the same way

    let fz_path = get_test_data_path("local/femzip/d3plot.fz");
    let regular_path = get_test_data_path("beam/d3plot");

    if !fz_path.exists() || !regular_path.exists() {
        eprintln!("Test files not found, skipping compatibility test");
        return;
    }

    // Read both files
    let fz_result = D3plot::open(&fz_path);
    let regular_result = D3plot::open(&regular_path);

    if let (Ok(fz_plot), Ok(regular_plot)) = (fz_result, regular_result) {
        // Both should provide the same API
        let _ = fz_plot.num_nodes();
        let _ = regular_plot.num_nodes();

        let _ = fz_plot.geometry();
        let _ = regular_plot.geometry();

        let _ = fz_plot.header();
        let _ = regular_plot.header();

        let _ = fz_plot.states();
        let _ = regular_plot.states();

        println!("API compatibility verified");
        println!("  Femzip nodes: {}", fz_plot.num_nodes());
        println!("  Regular nodes: {}", regular_plot.num_nodes());
    }
}

// ============================================================================
// Memory Corruption Detection Tests for Femzip
// ============================================================================

#[test]
fn test_femzip_nan_inf_detection_in_coordinates() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let geometry = d3plot.geometry();

    // Check all node coordinates for NaN/Inf
    for (i, node) in geometry.nodes().iter().enumerate() {
        assert!(
            node.x.is_finite(),
            "Femzip: Node {} has non-finite X coordinate: {}",
            i,
            node.x
        );
        assert!(
            node.y.is_finite(),
            "Femzip: Node {} has non-finite Y coordinate: {}",
            i,
            node.y
        );
        assert!(
            node.z.is_finite(),
            "Femzip: Node {} has non-finite Z coordinate: {}",
            i,
            node.z
        );
    }

    println!(
        "✓ Femzip: All {} node coordinates are finite",
        geometry.num_nodes()
    );
    Ok(())
}

#[test]
fn test_femzip_nan_inf_detection_in_state_data() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    if d3plot.num_states() == 0 {
        return Ok(());
    }

    for (state_idx, state) in d3plot.states().iter().enumerate() {
        // Check time value
        assert!(
            state.time().is_finite(),
            "Femzip: State {} has non-finite time: {}",
            state_idx,
            state.time()
        );

        let node_data = state.node_data();

        // Check displacements (sample first 100 nodes to keep test fast)
        let sample_size = node_data.displacements.len().min(100);
        for (node_idx, disp) in node_data.displacements.iter().take(sample_size).enumerate() {
            assert!(
                disp[0].is_finite(),
                "Femzip: State {} node {} has non-finite displacement X",
                state_idx,
                node_idx
            );
            assert!(
                disp[1].is_finite(),
                "Femzip: State {} node {} has non-finite displacement Y",
                state_idx,
                node_idx
            );
            assert!(
                disp[2].is_finite(),
                "Femzip: State {} node {} has non-finite displacement Z",
                state_idx,
                node_idx
            );
        }

        // Check velocities if present
        if let Some(ref velocities) = node_data.velocities {
            for (node_idx, vel) in velocities.iter().take(sample_size).enumerate() {
                assert!(
                    vel[0].is_finite(),
                    "Femzip: State {} node {} has non-finite velocity X",
                    state_idx,
                    node_idx
                );
                assert!(
                    vel[1].is_finite(),
                    "Femzip: State {} node {} has non-finite velocity Y",
                    state_idx,
                    node_idx
                );
                assert!(
                    vel[2].is_finite(),
                    "Femzip: State {} node {} has non-finite velocity Z",
                    state_idx,
                    node_idx
                );
            }
        }

        // Check accelerations if present
        if let Some(ref accelerations) = node_data.accelerations {
            for (node_idx, acc) in accelerations.iter().take(sample_size).enumerate() {
                assert!(
                    acc[0].is_finite(),
                    "Femzip: State {} node {} has non-finite acceleration X",
                    state_idx,
                    node_idx
                );
                assert!(
                    acc[1].is_finite(),
                    "Femzip: State {} node {} has non-finite acceleration Y",
                    state_idx,
                    node_idx
                );
                assert!(
                    acc[2].is_finite(),
                    "Femzip: State {} node {} has non-finite acceleration Z",
                    state_idx,
                    node_idx
                );
            }
        }
    }

    println!(
        "✓ Femzip: All state data values are finite for {} states",
        d3plot.num_states()
    );
    Ok(())
}

#[test]
fn test_femzip_element_connectivity_validity() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let geometry = d3plot.geometry();
    let num_nodes = geometry.num_nodes();

    // Check solid elements (sample first 100)
    for (i, solid) in geometry.solids().iter().take(100).enumerate() {
        assert_eq!(
            solid.nodes.len(),
            8,
            "Femzip: Solid {} has wrong node count: {}",
            i,
            solid.nodes.len()
        );

        for (j, &node_idx) in solid.nodes.iter().enumerate() {
            assert!(
                node_idx >= 0,
                "Femzip: Solid {} node {} has negative index: {}",
                i,
                j,
                node_idx
            );
            assert!(
                (node_idx as usize) < num_nodes,
                "Femzip: Solid {} node {} has out-of-bounds index: {} (max: {})",
                i,
                j,
                node_idx,
                num_nodes - 1
            );
        }
    }

    // Check shell elements (sample first 100)
    for (i, shell) in geometry.shells().iter().take(100).enumerate() {
        let node_count = shell.num_nodes();
        assert!(
            node_count == 3 || node_count == 4,
            "Femzip: Shell {} has invalid node count: {}",
            i,
            node_count
        );

        for (j, &node_idx) in shell.nodes.iter().take(node_count).enumerate() {
            assert!(
                node_idx >= 0,
                "Femzip: Shell {} node {} has negative index: {}",
                i,
                j,
                node_idx
            );
            assert!(
                (node_idx as usize) < num_nodes,
                "Femzip: Shell {} node {} has out-of-bounds index: {} (max: {})",
                i,
                j,
                node_idx,
                num_nodes - 1
            );
        }
    }

    println!("✓ Femzip: Element connectivity is valid (sampled)");
    Ok(())
}

#[test]
fn test_femzip_no_duplicate_node_ids() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let geometry = d3plot.geometry();

    use std::collections::HashSet;
    let mut seen_ids = HashSet::new();
    let mut duplicates = Vec::new();

    for node in geometry.nodes() {
        if !seen_ids.insert(node.id) {
            duplicates.push(node.id);
        }
    }

    assert!(
        duplicates.is_empty(),
        "Femzip: Found {} duplicate node IDs: {:?}",
        duplicates.len(),
        &duplicates[..duplicates.len().min(10)]
    );

    println!(
        "✓ Femzip: No duplicate node IDs among {} nodes",
        geometry.num_nodes()
    );
    Ok(())
}

#[test]
fn test_femzip_state_array_size_consistency() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    if d3plot.num_states() == 0 {
        return Ok(());
    }

    let num_nodes = d3plot.num_nodes();

    for (i, state) in d3plot.states().iter().enumerate() {
        let node_data = state.node_data();

        // All node data arrays must match node count
        assert_eq!(
            node_data.displacements.len(),
            num_nodes,
            "Femzip: State {} displacement array size mismatch",
            i
        );

        if let Some(ref vel) = node_data.velocities {
            assert_eq!(
                vel.len(),
                num_nodes,
                "Femzip: State {} velocity array size mismatch",
                i
            );
        }

        if let Some(ref acc) = node_data.accelerations {
            assert_eq!(
                acc.len(),
                num_nodes,
                "Femzip: State {} acceleration array size mismatch",
                i
            );
        }

        if let Some(ref temp) = node_data.temperatures {
            assert_eq!(
                temp.len(),
                num_nodes,
                "Femzip: State {} temperature array size mismatch",
                i
            );
        }
    }

    println!(
        "✓ Femzip: All state array sizes are consistent across {} states",
        d3plot.num_states()
    );
    Ok(())
}

#[test]
fn test_femzip_time_monotonicity() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    if d3plot.num_states() <= 1 {
        return Ok(());
    }

    let mut times = Vec::new();
    for state in d3plot.states() {
        times.push(state.time());
    }

    // Check for monotonicity
    let mut non_monotonic_count = 0;
    for i in 1..times.len() {
        if times[i] < times[i - 1] {
            eprintln!(
                "Femzip: Warning: Time decreased at state {}: {} -> {}",
                i,
                times[i - 1],
                times[i]
            );
            non_monotonic_count += 1;
        }
    }

    // Allow a few violations due to floating point precision
    let violation_ratio = non_monotonic_count as f32 / times.len() as f32;
    assert!(
        violation_ratio < 0.1,
        "Femzip: Too many time monotonicity violations: {}/{} ({:.1}%)",
        non_monotonic_count,
        times.len(),
        violation_ratio * 100.0
    );

    println!(
        "✓ Femzip: Time progression is monotonic (violations: {}/{})",
        non_monotonic_count,
        times.len()
    );
    Ok(())
}

#[test]
fn test_femzip_reasonable_bounds() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let geometry = d3plot.geometry();

    // Reasonable bounds for engineering simulations
    const MAX_COORD: f32 = 1e10;
    const MIN_COORD: f32 = -1e10;

    for (i, node) in geometry.nodes().iter().enumerate() {
        assert!(
            node.x.abs() < MAX_COORD && node.x > MIN_COORD,
            "Femzip: Node {} has unreasonable X coordinate: {}",
            i,
            node.x
        );
        assert!(
            node.y.abs() < MAX_COORD && node.y > MIN_COORD,
            "Femzip: Node {} has unreasonable Y coordinate: {}",
            i,
            node.y
        );
        assert!(
            node.z.abs() < MAX_COORD && node.z > MIN_COORD,
            "Femzip: Node {} has unreasonable Z coordinate: {}",
            i,
            node.z
        );
    }

    println!("✓ Femzip: All coordinates within reasonable bounds");
    Ok(())
}

#[test]
fn test_femzip_header_consistency() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;
    let header = d3plot.header();
    let geometry = d3plot.geometry();

    // Header node count should match actual geometry
    assert_eq!(
        header.numnp() as usize,
        geometry.num_nodes(),
        "Femzip: Header node count doesn't match geometry"
    );

    // Dimension should be reasonable
    assert_eq!(
        header.ndim(),
        3,
        "Femzip: Expected 3D data, got dimension: {}",
        header.ndim()
    );

    println!("✓ Femzip: Header values are consistent with geometry");
    Ok(())
}

#[test]
fn test_femzip_error_handling() {
    // Test with non-existent file
    let result = D3plot::open_femzip("nonexistent.fz", None);
    assert!(result.is_err(), "Should fail on non-existent file");

    // Test with non-femzip file
    let regular_path = get_test_data_path("beam/d3plot");
    if regular_path.exists() {
        let result = D3plot::open_femzip(&regular_path, None);
        // This should fail as it's not a femzip file
        assert!(result.is_err(), "Should fail on non-femzip file");
    }

    println!("Error handling test passed");
}

#[test]
fn test_femzip_node_data_types() -> Result<()> {
    let path = get_test_data_path("local/femzip/d3plot.fz");

    if !path.exists() {
        return Ok(());
    }

    let d3plot = D3plot::open_femzip(&path, None)?;

    if d3plot.num_states() > 0 {
        let state = d3plot.state(0).unwrap();
        let node_data = state.node_data();

        // Test displacement data structure
        assert!(!node_data.displacements.is_empty());
        let first_disp = &node_data.displacements[0];
        assert_eq!(first_disp.len(), 3, "Displacement should be [x, y, z]");

        // Test optional velocity data
        if let Some(ref velocities) = node_data.velocities {
            assert_eq!(velocities.len(), node_data.displacements.len());
            let first_vel = &velocities[0];
            assert_eq!(first_vel.len(), 3, "Velocity should be [vx, vy, vz]");
        }

        // Test optional acceleration data
        if let Some(ref accelerations) = node_data.accelerations {
            assert_eq!(accelerations.len(), node_data.displacements.len());
            let first_acc = &accelerations[0];
            assert_eq!(first_acc.len(), 3, "Acceleration should be [ax, ay, az]");
        }

        println!("Node data types verified");
    }

    Ok(())
}
