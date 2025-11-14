//! Data sanitization module for auto-fixing corrupted d3plot data
//!
//! This module provides functions to detect and automatically repair common
//! corruption issues in d3plot files. The sanitization is applied automatically
//! when opening d3plot files through `D3plot::open()` or `D3plot::open_femzip()`.
//!
//! ## What Gets Fixed
//!
//! 1. **NaN/Inf Values** - Replaced with 0.0
//!    - Node coordinates (x, y, z)
//!    - Displacements, velocities, accelerations
//!    - Temperatures
//!    - Global variables
//!
//! 2. **Invalid Node Indices** - Clamped to valid range [0, num_nodes-1]
//!    - Negative indices set to 0
//!    - Out-of-bounds indices set to 0
//!    - Applies to all element types (solids, shells, beams)
//!
//! 3. **Duplicate IDs** - Automatically renumbered
//!    - Node IDs made unique
//!    - Element IDs made unique within each type
//!    - Sequential numbering starting from max_id + 1
//!
//! 4. **Time Monotonicity** - Fixed to ensure time progresses forward
//!    - Backwards jumps corrected to prev_time + 0.001
//!    - NaN/Inf times interpolated
//!    - Maintains causality in simulation results
//!
//! 5. **Extreme Values** - Clamped to reasonable bounds
//!    - Coordinates limited to ±1e10
//!    - Velocities limited to ~1e9 (below speed of light)
//!    - Prevents overflow and unrealistic simulation data
//!
//! ## Statistics
//!
//! After opening a file, you can check `D3plot::sanitize_stats()` to see
//! what corrections were applied:
//!
//! ```no_run
//! use d3plot::D3plot;
//!
//! let d3plot = D3plot::open("d3plot").unwrap();
//! let stats = d3plot.sanitize_stats();
//!
//! if stats.has_fixes() {
//!     println!("Applied {} fixes", stats.total_fixes());
//!     println!("  - Fixed {} invalid node indices",
//!              stats.invalid_solid_indices_fixed +
//!              stats.invalid_shell_indices_fixed +
//!              stats.invalid_beam_indices_fixed);
//!     println!("  - Renumbered {} duplicate IDs",
//!              stats.duplicate_node_ids_fixed +
//!              stats.duplicate_solid_ids_fixed +
//!              stats.duplicate_shell_ids_fixed);
//! }
//! ```
//!
//! ## Configuration
//!
//! Currently, sanitization uses default settings that fix all detected issues.
//! Warnings are logged to stderr when fixes are applied. To disable warnings,
//! set the `log_warnings` field to false in `SanitizeConfig`.

use crate::geometry::{Geometry, Node};
use crate::state::State;
use std::collections::HashSet;

/// Configuration for data sanitization
#[derive(Debug, Clone)]
pub struct SanitizeConfig {
    /// Whether to fix NaN/Inf values (replace with 0.0)
    pub fix_nan_inf: bool,
    /// Whether to fix out-of-bounds node indices
    pub fix_invalid_indices: bool,
    /// Whether to renumber duplicate IDs
    pub fix_duplicate_ids: bool,
    /// Whether to fix non-monotonic time values
    pub fix_time_monotonicity: bool,
    /// Whether to clamp extreme values
    pub fix_extreme_values: bool,
    /// Maximum reasonable coordinate value
    pub max_coordinate: f32,
    /// Maximum reasonable velocity value
    pub max_velocity: f32,
    /// Whether to log warnings when fixes are applied
    pub log_warnings: bool,
}

impl Default for SanitizeConfig {
    fn default() -> Self {
        SanitizeConfig {
            fix_nan_inf: true,
            fix_invalid_indices: true,
            fix_duplicate_ids: true,
            fix_time_monotonicity: true,
            fix_extreme_values: true,
            max_coordinate: 1e10,
            max_velocity: 1e9,
            log_warnings: true,
        }
    }
}

/// Statistics about sanitization operations performed
#[derive(Debug, Default, Clone)]
pub struct SanitizeStats {
    pub nan_coordinates_fixed: usize,
    pub nan_displacements_fixed: usize,
    pub nan_velocities_fixed: usize,
    pub nan_accelerations_fixed: usize,
    pub nan_temperatures_fixed: usize,
    pub invalid_solid_indices_fixed: usize,
    pub invalid_shell_indices_fixed: usize,
    pub invalid_beam_indices_fixed: usize,
    pub duplicate_node_ids_fixed: usize,
    pub duplicate_solid_ids_fixed: usize,
    pub duplicate_shell_ids_fixed: usize,
    pub duplicate_beam_ids_fixed: usize,
    pub time_corrections: usize,
    pub extreme_coordinates_clamped: usize,
    pub extreme_velocities_clamped: usize,
}

impl SanitizeStats {
    pub fn total_fixes(&self) -> usize {
        self.nan_coordinates_fixed
            + self.nan_displacements_fixed
            + self.nan_velocities_fixed
            + self.nan_accelerations_fixed
            + self.nan_temperatures_fixed
            + self.invalid_solid_indices_fixed
            + self.invalid_shell_indices_fixed
            + self.invalid_beam_indices_fixed
            + self.duplicate_node_ids_fixed
            + self.duplicate_solid_ids_fixed
            + self.duplicate_shell_ids_fixed
            + self.duplicate_beam_ids_fixed
            + self.time_corrections
            + self.extreme_coordinates_clamped
            + self.extreme_velocities_clamped
    }

    pub fn has_fixes(&self) -> bool {
        self.total_fixes() > 0
    }
}

/// Sanitize a single f32 value, replacing NaN/Inf with 0.0
#[inline]
fn sanitize_f32(value: f32, config: &SanitizeConfig) -> (f32, bool) {
    if config.fix_nan_inf && !value.is_finite() {
        (0.0, true)
    } else if config.fix_extreme_values && value.abs() > config.max_coordinate {
        (value.signum() * config.max_coordinate, true)
    } else {
        (value, false)
    }
}

/// Sanitize node coordinates
pub fn sanitize_nodes(nodes: &mut [Node], config: &SanitizeConfig) -> usize {
    let mut fixes = 0;

    for node in nodes.iter_mut() {
        let (new_x, fixed_x) = sanitize_f32(node.x, config);
        let (new_y, fixed_y) = sanitize_f32(node.y, config);
        let (new_z, fixed_z) = sanitize_f32(node.z, config);

        if fixed_x || fixed_y || fixed_z {
            if config.log_warnings {
                eprintln!(
                    "⚠ Sanitized node {} coordinates: ({}, {}, {}) -> ({}, {}, {})",
                    node.id, node.x, node.y, node.z, new_x, new_y, new_z
                );
            }
            node.x = new_x;
            node.y = new_y;
            node.z = new_z;
            fixes += 1;
        }
    }

    fixes
}

/// Sanitize element node indices in geometry
pub fn sanitize_element_indices(
    geometry: &mut Geometry,
    config: &SanitizeConfig,
) -> (usize, usize, usize) {
    if !config.fix_invalid_indices {
        return (0, 0, 0);
    }

    let num_nodes = geometry.num_nodes();
    let max_index = (num_nodes - 1) as i64;

    let mut solid_fixes = 0;
    let mut shell_fixes = 0;
    let mut beam_fixes = 0;

    // Fix solid element indices
    for (elem_idx, solid) in geometry.solids_mut().iter_mut().enumerate() {
        for (node_idx, node_ref) in solid.nodes.iter_mut().enumerate() {
            if *node_ref < 0 || *node_ref > max_index {
                if config.log_warnings && solid_fixes < 10 {
                    eprintln!(
                        "⚠ Sanitized solid {} node {} index: {} -> 0 (max: {})",
                        elem_idx, node_idx, *node_ref, max_index
                    );
                }
                *node_ref = 0;
                solid_fixes += 1;
            }
        }
    }

    // Fix shell element indices
    for (elem_idx, shell) in geometry.shells_mut().iter_mut().enumerate() {
        for (node_idx, node_ref) in shell.nodes.iter_mut().enumerate() {
            if *node_ref < 0 || *node_ref > max_index {
                if config.log_warnings && shell_fixes < 10 {
                    eprintln!(
                        "⚠ Sanitized shell {} node {} index: {} -> 0 (max: {})",
                        elem_idx, node_idx, *node_ref, max_index
                    );
                }
                *node_ref = 0;
                shell_fixes += 1;
            }
        }
    }

    // Fix beam element indices
    for (elem_idx, beam) in geometry.beams_mut().iter_mut().enumerate() {
        for (node_idx, node_ref) in beam.nodes.iter_mut().enumerate() {
            if *node_ref < 0 || *node_ref > max_index {
                if config.log_warnings && beam_fixes < 10 {
                    eprintln!(
                        "⚠ Sanitized beam {} node {} index: {} -> 0 (max: {})",
                        elem_idx, node_idx, *node_ref, max_index
                    );
                }
                *node_ref = 0;
                beam_fixes += 1;
            }
        }
    }

    let total_fixes = solid_fixes + shell_fixes + beam_fixes;
    if total_fixes > 0 && config.log_warnings {
        eprintln!(
            "⚠ Fixed {} invalid node indices: {} solids, {} shells, {} beams",
            total_fixes, solid_fixes, shell_fixes, beam_fixes
        );
    }

    (solid_fixes, shell_fixes, beam_fixes)
}

/// Renumber duplicate node IDs
pub fn fix_duplicate_node_ids(nodes: &mut [Node], config: &SanitizeConfig) -> usize {
    if !config.fix_duplicate_ids {
        return 0;
    }

    let mut seen_ids = HashSet::new();
    let mut fixes = 0;
    let mut next_id = nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1;

    for node in nodes.iter_mut() {
        if !seen_ids.insert(node.id) {
            // Duplicate found
            if config.log_warnings && fixes < 10 {
                eprintln!("⚠ Renumbered duplicate node ID {} -> {}", node.id, next_id);
            }
            node.id = next_id;
            next_id += 1;
            fixes += 1;
        }
    }

    if fixes > 0 && config.log_warnings {
        eprintln!("⚠ Renumbered {} duplicate node IDs", fixes);
    }

    fixes
}

/// Fix duplicate element IDs in Geometry
pub fn fix_duplicate_element_ids(
    geometry: &mut Geometry,
    config: &SanitizeConfig,
) -> (usize, usize, usize) {
    if !config.fix_duplicate_ids {
        return (0, 0, 0);
    }

    let mut solid_fixes = 0;
    let mut shell_fixes = 0;
    let mut beam_fixes = 0;

    // Fix solid IDs
    let mut seen_ids = HashSet::new();
    let mut next_id = 1i64;

    for solid in geometry.solids_mut() {
        if !seen_ids.insert(solid.id) {
            solid.id = next_id;
            next_id += 1;
            solid_fixes += 1;
        } else {
            next_id = next_id.max(solid.id + 1);
        }
    }

    // Fix shell IDs
    seen_ids.clear();
    next_id = 1;
    for shell in geometry.shells_mut() {
        if !seen_ids.insert(shell.id) {
            shell.id = next_id;
            next_id += 1;
            shell_fixes += 1;
        } else {
            next_id = next_id.max(shell.id + 1);
        }
    }

    // Fix beam IDs
    seen_ids.clear();
    next_id = 1;
    for beam in geometry.beams_mut() {
        if !seen_ids.insert(beam.id) {
            beam.id = next_id;
            next_id += 1;
            beam_fixes += 1;
        } else {
            next_id = next_id.max(beam.id + 1);
        }
    }

    if (solid_fixes + shell_fixes + beam_fixes) > 0 && config.log_warnings {
        eprintln!(
            "⚠ Renumbered duplicate element IDs: {} solids, {} shells, {} beams",
            solid_fixes, shell_fixes, beam_fixes
        );
    }

    (solid_fixes, shell_fixes, beam_fixes)
}

/// Sanitize state data (displacements, velocities, etc.)
pub fn sanitize_state_data(states: &mut [State], config: &SanitizeConfig) -> SanitizeStats {
    let mut stats = SanitizeStats::default();

    for state in states.iter_mut() {
        // Sanitize node displacements
        for disp in state.node_data_mut().displacements.iter_mut() {
            for i in 0..3 {
                let (new_val, fixed) = sanitize_f32(disp[i], config);
                if fixed {
                    disp[i] = new_val;
                    stats.nan_displacements_fixed += 1;
                }
            }
        }

        // Sanitize velocities if present
        if let Some(ref mut velocities) = state.node_data_mut().velocities {
            for vel in velocities.iter_mut() {
                for i in 0..3 {
                    // Use max_velocity for velocity bounds
                    let value = vel[i];
                    let fixed = if config.fix_nan_inf && !value.is_finite() {
                        vel[i] = 0.0;
                        true
                    } else if config.fix_extreme_values {
                        let speed_sq = vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2];
                        if speed_sq > config.max_velocity * config.max_velocity {
                            // Scale down velocity vector to slightly less than max to avoid floating point issues
                            let scale = (config.max_velocity * 0.9999) / speed_sq.sqrt();
                            vel[0] *= scale;
                            vel[1] *= scale;
                            vel[2] *= scale;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };

                    if fixed {
                        stats.nan_velocities_fixed += 1;
                        break; // Only count once per velocity vector
                    }
                }
            }
        }

        // Sanitize accelerations if present
        if let Some(ref mut accelerations) = state.node_data_mut().accelerations {
            for acc in accelerations.iter_mut() {
                for i in 0..3 {
                    let (new_val, fixed) = sanitize_f32(acc[i], config);
                    if fixed {
                        acc[i] = new_val;
                        stats.nan_accelerations_fixed += 1;
                    }
                }
            }
        }

        // Sanitize temperatures if present
        if let Some(ref mut temperatures) = state.node_data_mut().temperatures {
            for temp in temperatures.iter_mut() {
                let (new_val, fixed) = sanitize_f32(*temp, config);
                if fixed {
                    *temp = new_val;
                    stats.nan_temperatures_fixed += 1;
                }
            }
        }
    }

    if stats.has_fixes() && config.log_warnings {
        eprintln!("⚠ Sanitized state data:");
        if stats.nan_displacements_fixed > 0 {
            eprintln!("  - {} displacement values", stats.nan_displacements_fixed);
        }
        if stats.nan_velocities_fixed > 0 {
            eprintln!("  - {} velocity values", stats.nan_velocities_fixed);
        }
        if stats.nan_accelerations_fixed > 0 {
            eprintln!("  - {} acceleration values", stats.nan_accelerations_fixed);
        }
        if stats.nan_temperatures_fixed > 0 {
            eprintln!("  - {} temperature values", stats.nan_temperatures_fixed);
        }
    }

    stats
}

/// Fix non-monotonic time values in states
pub fn fix_time_monotonicity(states: &mut [State], config: &SanitizeConfig) -> usize {
    if !config.fix_time_monotonicity || states.len() <= 1 {
        return 0;
    }

    let mut fixes = 0;

    // First pass: fix obviously wrong times (negative, huge jumps backwards)
    for i in 1..states.len() {
        let prev_time = states[i - 1].time;
        let curr_time = states[i].time;

        if !curr_time.is_finite() {
            // NaN/Inf time - interpolate or use previous + small delta
            states[i].time = prev_time + 0.001;
            fixes += 1;
        } else if curr_time < prev_time - 1e-6 {
            // Time went backwards significantly
            // Set to previous time + small increment
            states[i].time = prev_time + 0.001;
            if config.log_warnings && fixes < 10 {
                eprintln!(
                    "⚠ Fixed time at state {}: {} -> {}",
                    i, curr_time, states[i].time
                );
            }
            fixes += 1;
        }
    }

    if fixes > 0 && config.log_warnings {
        eprintln!("⚠ Fixed {} time monotonicity violations", fixes);
    }

    fixes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_f32_nan() {
        let config = SanitizeConfig::default();
        let (result, fixed) = sanitize_f32(f32::NAN, &config);
        assert_eq!(result, 0.0);
        assert!(fixed);
    }

    #[test]
    fn test_sanitize_f32_inf() {
        let config = SanitizeConfig::default();
        let (result, fixed) = sanitize_f32(f32::INFINITY, &config);
        assert_eq!(result, 0.0);
        assert!(fixed);
    }

    #[test]
    fn test_sanitize_f32_normal() {
        let config = SanitizeConfig::default();
        let (result, fixed) = sanitize_f32(42.0, &config);
        assert_eq!(result, 42.0);
        assert!(!fixed);
    }

    #[test]
    fn test_sanitize_f32_extreme() {
        let mut config = SanitizeConfig::default();
        config.max_coordinate = 100.0;
        let (result, fixed) = sanitize_f32(1000.0, &config);
        assert_eq!(result, 100.0);
        assert!(fixed);
    }

    #[test]
    fn test_fix_duplicate_node_ids() {
        let mut config = SanitizeConfig::default();
        config.log_warnings = false;

        let mut nodes = vec![
            Node::new(1, 0.0, 0.0, 0.0),
            Node::new(1, 1.0, 0.0, 0.0),
            Node::new(2, 2.0, 0.0, 0.0),
        ];

        let fixes = fix_duplicate_node_ids(&mut nodes, &config);
        assert_eq!(fixes, 1);
        assert_eq!(nodes[0].id, 1);
        assert_eq!(nodes[1].id, 3); // Renumbered
        assert_eq!(nodes[2].id, 2);
    }
}
