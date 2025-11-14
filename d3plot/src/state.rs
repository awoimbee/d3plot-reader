//! State module for d3plot files
//!
//! This module handles the time step data from d3plot files, including
//! node displacements, velocities, accelerations, and element stresses/strains.

use std::fmt;

/// Represents data for all nodes at a specific time step
#[derive(Debug, Clone)]
pub struct NodeData {
    /// Displacements [x, y, z] for each node
    pub displacements: Vec<[f32; 3]>,
    /// Velocities [x, y, z] for each node (if available)
    pub velocities: Option<Vec<[f32; 3]>>,
    /// Accelerations [x, y, z] for each node (if available)
    pub accelerations: Option<Vec<[f32; 3]>>,
    /// Temperatures for each node (if available)
    pub temperatures: Option<Vec<f32>>,
}

impl NodeData {
    /// Create new node data with displacements only
    pub fn new(displacements: Vec<[f32; 3]>) -> Self {
        NodeData {
            displacements,
            velocities: None,
            accelerations: None,
            temperatures: None,
        }
    }

    /// Create node data with pre-allocated capacity
    pub fn with_capacity(num_nodes: usize) -> Self {
        NodeData {
            displacements: Vec::with_capacity(num_nodes),
            velocities: None,
            accelerations: None,
            temperatures: None,
        }
    }

    /// Get the number of nodes
    pub fn num_nodes(&self) -> usize {
        self.displacements.len()
    }

    /// Get displacement for a specific node
    pub fn displacement(&self, index: usize) -> Option<[f32; 3]> {
        self.displacements.get(index).copied()
    }

    /// Get velocity for a specific node
    pub fn velocity(&self, index: usize) -> Option<[f32; 3]> {
        self.velocities.as_ref()?.get(index).copied()
    }

    /// Get acceleration for a specific node
    pub fn acceleration(&self, index: usize) -> Option<[f32; 3]> {
        self.accelerations.as_ref()?.get(index).copied()
    }

    /// Get temperature for a specific node
    pub fn temperature(&self, index: usize) -> Option<f32> {
        self.temperatures.as_ref()?.get(index).copied()
    }

    /// Check if velocities are available
    pub fn has_velocities(&self) -> bool {
        self.velocities.is_some()
    }

    /// Check if accelerations are available
    pub fn has_accelerations(&self) -> bool {
        self.accelerations.is_some()
    }

    /// Check if temperatures are available
    pub fn has_temperatures(&self) -> bool {
        self.temperatures.is_some()
    }
}

/// Represents element data (stresses, strains, etc.)
#[derive(Debug, Clone)]
pub struct ElementData {
    /// Element type identifier
    pub element_type: String,
    /// Stress/strain data for each element
    pub data: Vec<Vec<f32>>,
    /// History variables for each element (if available)
    pub history: Option<Vec<Vec<f32>>>,
}

impl ElementData {
    /// Create new element data
    pub fn new(element_type: String, data: Vec<Vec<f32>>) -> Self {
        ElementData {
            element_type,
            data,
            history: None,
        }
    }

    /// Get the number of elements
    pub fn num_elements(&self) -> usize {
        self.data.len()
    }

    /// Get data for a specific element
    pub fn get(&self, index: usize) -> Option<&[f32]> {
        self.data.get(index).map(|v| v.as_slice())
    }

    /// Get history variables for a specific element
    pub fn history(&self, index: usize) -> Option<&[f32]> {
        self.history.as_ref()?.get(index).map(|v| v.as_slice())
    }
}

/// Represents a complete state (time step) in the simulation
#[derive(Debug, Clone)]
pub struct State {
    /// Time value for this state
    pub time: f32,
    /// Global data (kinetic energy, internal energy, etc.)
    pub global_data: Vec<f32>,
    /// Node data
    pub node_data: NodeData,
    /// Solid element data
    pub solid_data: Option<ElementData>,
    /// Shell element data
    pub shell_data: Option<ElementData>,
    /// Beam element data
    pub beam_data: Option<ElementData>,
    /// Thick shell element data
    pub thick_shell_data: Option<ElementData>,
    /// Deletion flags for elements (if tracking deletion)
    pub deletion_info: Option<DeletionInfo>,
}

impl State {
    /// Create a new state
    pub fn new(time: f32, node_data: NodeData) -> Self {
        State {
            time,
            global_data: Vec::new(),
            node_data,
            solid_data: None,
            shell_data: None,
            beam_data: None,
            thick_shell_data: None,
            deletion_info: None,
        }
    }

    /// Get the time for this state
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Get the node data
    pub fn node_data(&self) -> &NodeData {
        &self.node_data
    }

    /// Get the node data mutably
    pub fn node_data_mut(&mut self) -> &mut NodeData {
        &mut self.node_data
    }

    /// Get solid element data if available
    pub fn solid_data(&self) -> Option<&ElementData> {
        self.solid_data.as_ref()
    }

    /// Get shell element data if available
    pub fn shell_data(&self) -> Option<&ElementData> {
        self.shell_data.as_ref()
    }

    /// Get beam element data if available
    pub fn beam_data(&self) -> Option<&ElementData> {
        self.beam_data.as_ref()
    }

    /// Get thick shell element data if available
    pub fn thick_shell_data(&self) -> Option<&ElementData> {
        self.thick_shell_data.as_ref()
    }

    /// Get global data values
    pub fn global_data(&self) -> &[f32] {
        &self.global_data
    }

    /// Get kinetic energy (typically first global variable)
    pub fn kinetic_energy(&self) -> Option<f32> {
        self.global_data.first().copied()
    }

    /// Get internal energy (typically second global variable)
    pub fn internal_energy(&self) -> Option<f32> {
        self.global_data.get(1).copied()
    }

    /// Get total energy
    pub fn total_energy(&self) -> Option<f32> {
        let ke = self.kinetic_energy()?;
        let ie = self.internal_energy()?;
        Some(ke + ie)
    }

    /// Check if an element is deleted
    pub fn is_element_deleted(&self, element_type: &str, index: usize) -> bool {
        if let Some(ref deletion) = self.deletion_info {
            deletion.is_deleted(element_type, index)
        } else {
            false
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "State at time: {:.6}", self.time)?;
        writeln!(f, "  Nodes: {}", self.node_data.num_nodes())?;

        if let Some(ref solid) = self.solid_data {
            writeln!(f, "  Solid elements: {}", solid.num_elements())?;
        }
        if let Some(ref shell) = self.shell_data {
            writeln!(f, "  Shell elements: {}", shell.num_elements())?;
        }
        if let Some(ref beam) = self.beam_data {
            writeln!(f, "  Beam elements: {}", beam.num_elements())?;
        }

        if let Some(ke) = self.kinetic_energy() {
            writeln!(f, "  Kinetic Energy: {:.6e}", ke)?;
        }
        if let Some(ie) = self.internal_energy() {
            writeln!(f, "  Internal Energy: {:.6e}", ie)?;
        }
        if let Some(te) = self.total_energy() {
            writeln!(f, "  Total Energy: {:.6e}", te)?;
        }

        Ok(())
    }
}

/// Information about element deletion
#[derive(Debug, Clone)]
pub struct DeletionInfo {
    /// Deleted solid elements (true = deleted)
    pub deleted_solids: Vec<bool>,
    /// Deleted shell elements (true = deleted)
    pub deleted_shells: Vec<bool>,
    /// Deleted beam elements (true = deleted)
    pub deleted_beams: Vec<bool>,
    /// Deleted thick shell elements (true = deleted)
    pub deleted_thick_shells: Vec<bool>,
}

impl DeletionInfo {
    /// Create new deletion info
    pub fn new() -> Self {
        DeletionInfo {
            deleted_solids: Vec::new(),
            deleted_shells: Vec::new(),
            deleted_beams: Vec::new(),
            deleted_thick_shells: Vec::new(),
        }
    }

    /// Create with pre-allocated capacity
    pub fn with_capacity(
        num_solids: usize,
        num_shells: usize,
        num_beams: usize,
        num_thick_shells: usize,
    ) -> Self {
        DeletionInfo {
            deleted_solids: vec![false; num_solids],
            deleted_shells: vec![false; num_shells],
            deleted_beams: vec![false; num_beams],
            deleted_thick_shells: vec![false; num_thick_shells],
        }
    }

    /// Check if an element is deleted
    pub fn is_deleted(&self, element_type: &str, index: usize) -> bool {
        match element_type.to_lowercase().as_str() {
            "solid" => self.deleted_solids.get(index).copied().unwrap_or(false),
            "shell" => self.deleted_shells.get(index).copied().unwrap_or(false),
            "beam" => self.deleted_beams.get(index).copied().unwrap_or(false),
            "thick_shell" | "thickshell" => self
                .deleted_thick_shells
                .get(index)
                .copied()
                .unwrap_or(false),
            _ => false,
        }
    }

    /// Get total number of deleted elements
    pub fn total_deleted(&self) -> usize {
        self.deleted_solids.iter().filter(|&&x| x).count()
            + self.deleted_shells.iter().filter(|&&x| x).count()
            + self.deleted_beams.iter().filter(|&&x| x).count()
            + self.deleted_thick_shells.iter().filter(|&&x| x).count()
    }
}

impl Default for DeletionInfo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_data_creation() {
        let displacements = vec![[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]];
        let node_data = NodeData::new(displacements);
        assert_eq!(node_data.num_nodes(), 2);
        assert_eq!(node_data.displacement(0), Some([0.0, 0.0, 0.0]));
        assert_eq!(node_data.displacement(1), Some([1.0, 2.0, 3.0]));
    }

    #[test]
    fn test_node_data_with_velocities() {
        let mut node_data = NodeData::new(vec![[0.0, 0.0, 0.0]]);
        node_data.velocities = Some(vec![[1.0, 2.0, 3.0]]);
        assert!(node_data.has_velocities());
        assert_eq!(node_data.velocity(0), Some([1.0, 2.0, 3.0]));
    }

    #[test]
    fn test_element_data() {
        let data = vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]];
        let elem_data = ElementData::new("solid".to_string(), data);
        assert_eq!(elem_data.num_elements(), 2);
        assert_eq!(elem_data.get(0), Some(&[1.0, 2.0, 3.0][..]));
    }

    #[test]
    fn test_state_creation() {
        let node_data = NodeData::new(vec![[0.0, 0.0, 0.0]]);
        let state = State::new(1.5, node_data);
        assert_eq!(state.time(), 1.5);
        assert_eq!(state.node_data().num_nodes(), 1);
    }

    #[test]
    fn test_state_with_global_data() {
        let node_data = NodeData::new(vec![[0.0, 0.0, 0.0]]);
        let mut state = State::new(1.0, node_data);
        state.global_data = vec![100.0, 200.0];

        assert_eq!(state.kinetic_energy(), Some(100.0));
        assert_eq!(state.internal_energy(), Some(200.0));
        assert_eq!(state.total_energy(), Some(300.0));
    }

    #[test]
    fn test_deletion_info() {
        let mut deletion = DeletionInfo::with_capacity(2, 3, 1, 0);
        deletion.deleted_solids[0] = true;
        deletion.deleted_shells[1] = true;

        assert!(deletion.is_deleted("solid", 0));
        assert!(!deletion.is_deleted("solid", 1));
        assert!(deletion.is_deleted("shell", 1));
        assert_eq!(deletion.total_deleted(), 2);
    }
}
