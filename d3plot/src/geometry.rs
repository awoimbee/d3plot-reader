//! Geometry module for d3plot files
//!
//! This module handles the geometric data from d3plot files, including
//! nodes, elements, and their connectivity information.

use crate::error::{D3plotError, Result};
use std::fmt;

/// Represents a node in the FEM model
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Node ID
    pub id: i64,
    /// X coordinate
    pub x: f32,
    /// Y coordinate
    pub y: f32,
    /// Z coordinate
    pub z: f32,
}

impl Node {
    /// Create a new node
    pub fn new(id: i64, x: f32, y: f32, z: f32) -> Self {
        Node { id, x, y, z }
    }

    /// Get the position as an array
    pub fn position(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    /// Calculate distance to another node
    pub fn distance_to(&self, other: &Node) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// Element type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementType {
    /// Solid element (8-node brick)
    Solid,
    /// Shell element (4-node quad)
    Shell,
    /// Beam element (2-node line)
    Beam,
    /// Thick shell element
    ThickShell,
}

impl fmt::Display for ElementType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ElementType::Solid => write!(f, "Solid"),
            ElementType::Shell => write!(f, "Shell"),
            ElementType::Beam => write!(f, "Beam"),
            ElementType::ThickShell => write!(f, "ThickShell"),
        }
    }
}

/// Represents an element in the FEM model
#[derive(Debug, Clone)]
pub struct Element {
    /// Element ID
    pub id: i64,
    /// Element type
    pub element_type: ElementType,
    /// Part ID
    pub part_id: i32,
    /// Material ID
    pub material_id: i32,
    /// Node connectivity (node IDs)
    pub nodes: Vec<i64>,
}

impl Element {
    /// Create a new solid element (8 nodes)
    pub fn new_solid(id: i64, part_id: i32, material_id: i32, nodes: Vec<i64>) -> Result<Self> {
        if nodes.len() != 8 {
            return Err(D3plotError::invalid_geometry(format!(
                "Solid element must have 8 nodes, got {}",
                nodes.len()
            )));
        }
        Ok(Element {
            id,
            element_type: ElementType::Solid,
            part_id,
            material_id,
            nodes,
        })
    }

    /// Create a new shell element (4 nodes)
    pub fn new_shell(id: i64, part_id: i32, material_id: i32, nodes: Vec<i64>) -> Result<Self> {
        if nodes.len() != 4 {
            return Err(D3plotError::invalid_geometry(format!(
                "Shell element must have 4 nodes, got {}",
                nodes.len()
            )));
        }
        Ok(Element {
            id,
            element_type: ElementType::Shell,
            part_id,
            material_id,
            nodes,
        })
    }

    /// Create a new beam element (2-5 nodes)
    pub fn new_beam(id: i64, part_id: i32, material_id: i32, nodes: Vec<i64>) -> Result<Self> {
        if nodes.len() < 2 || nodes.len() > 5 {
            return Err(D3plotError::invalid_geometry(format!(
                "Beam element must have 2-5 nodes, got {}",
                nodes.len()
            )));
        }
        Ok(Element {
            id,
            element_type: ElementType::Beam,
            part_id,
            material_id,
            nodes,
        })
    }

    /// Create a new thick shell element (8 nodes)
    pub fn new_thick_shell(
        id: i64,
        part_id: i32,
        material_id: i32,
        nodes: Vec<i64>,
    ) -> Result<Self> {
        if nodes.len() != 8 {
            return Err(D3plotError::invalid_geometry(format!(
                "Thick shell element must have 8 nodes, got {}",
                nodes.len()
            )));
        }
        Ok(Element {
            id,
            element_type: ElementType::ThickShell,
            part_id,
            material_id,
            nodes,
        })
    }

    /// Get the number of nodes in this element
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }
}

/// Geometry structure containing all nodes and elements
#[derive(Debug, Clone)]
pub struct Geometry {
    /// All nodes in the model
    nodes: Vec<Node>,
    /// Solid elements
    solids: Vec<Element>,
    /// Shell elements
    shells: Vec<Element>,
    /// Beam elements
    beams: Vec<Element>,
    /// Thick shell elements
    thick_shells: Vec<Element>,
}

impl Geometry {
    /// Create a new empty geometry
    pub fn new() -> Self {
        Geometry {
            nodes: Vec::new(),
            solids: Vec::new(),
            shells: Vec::new(),
            beams: Vec::new(),
            thick_shells: Vec::new(),
        }
    }

    /// Create geometry with pre-allocated capacity
    pub fn with_capacity(
        num_nodes: usize,
        num_solids: usize,
        num_shells: usize,
        num_beams: usize,
        num_thick_shells: usize,
    ) -> Self {
        Geometry {
            nodes: Vec::with_capacity(num_nodes),
            solids: Vec::with_capacity(num_solids),
            shells: Vec::with_capacity(num_shells),
            beams: Vec::with_capacity(num_beams),
            thick_shells: Vec::with_capacity(num_thick_shells),
        }
    }

    /// Add a node to the geometry
    pub fn add_node(&mut self, node: Node) {
        self.nodes.push(node);
    }

    /// Add multiple nodes
    pub fn add_nodes(&mut self, nodes: Vec<Node>) {
        self.nodes.extend(nodes);
    }

    /// Add a solid element
    pub fn add_solid(&mut self, element: Element) -> Result<()> {
        if element.element_type != ElementType::Solid {
            return Err(D3plotError::invalid_geometry("Element is not a solid"));
        }
        self.solids.push(element);
        Ok(())
    }

    /// Add a shell element
    pub fn add_shell(&mut self, element: Element) -> Result<()> {
        if element.element_type != ElementType::Shell {
            return Err(D3plotError::invalid_geometry("Element is not a shell"));
        }
        self.shells.push(element);
        Ok(())
    }

    /// Add a beam element
    pub fn add_beam(&mut self, element: Element) -> Result<()> {
        if element.element_type != ElementType::Beam {
            return Err(D3plotError::invalid_geometry("Element is not a beam"));
        }
        self.beams.push(element);
        Ok(())
    }

    /// Add a thick shell element
    pub fn add_thick_shell(&mut self, element: Element) -> Result<()> {
        if element.element_type != ElementType::ThickShell {
            return Err(D3plotError::invalid_geometry(
                "Element is not a thick shell",
            ));
        }
        self.thick_shells.push(element);
        Ok(())
    }

    /// Get all nodes
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Get all nodes mutably
    pub fn nodes_mut(&mut self) -> &mut [Node] {
        &mut self.nodes
    }

    /// Get a specific node by index
    pub fn node(&self, index: usize) -> Option<&Node> {
        self.nodes.get(index)
    }

    /// Find a node by ID
    pub fn find_node_by_id(&self, id: i64) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Get all solid elements
    pub fn solids(&self) -> &[Element] {
        &self.solids
    }

    /// Get all solid elements mutably
    pub fn solids_mut(&mut self) -> &mut [Element] {
        &mut self.solids
    }

    /// Get a specific solid element by index
    pub fn solid(&self, index: usize) -> Option<&Element> {
        self.solids.get(index)
    }

    /// Get all shell elements
    pub fn shells(&self) -> &[Element] {
        &self.shells
    }

    /// Get all shell elements mutably
    pub fn shells_mut(&mut self) -> &mut [Element] {
        &mut self.shells
    }

    /// Get a specific shell element by index
    pub fn shell(&self, index: usize) -> Option<&Element> {
        self.shells.get(index)
    }

    /// Get all beam elements
    pub fn beams(&self) -> &[Element] {
        &self.beams
    }

    /// Get all beam elements mutably
    pub fn beams_mut(&mut self) -> &mut [Element] {
        &mut self.beams
    }

    /// Get a specific beam element by index
    pub fn beam(&self, index: usize) -> Option<&Element> {
        self.beams.get(index)
    }

    /// Get all thick shell elements
    pub fn thick_shells(&self) -> &[Element] {
        &self.thick_shells
    }

    /// Get all thick shell elements mutably
    pub fn thick_shells_mut(&mut self) -> &mut [Element] {
        &mut self.thick_shells
    }

    /// Get a specific thick shell element by index
    pub fn thick_shell(&self, index: usize) -> Option<&Element> {
        self.thick_shells.get(index)
    }

    /// Get the number of nodes
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Get the number of solid elements
    pub fn num_solids(&self) -> usize {
        self.solids.len()
    }

    /// Get the number of shell elements
    pub fn num_shells(&self) -> usize {
        self.shells.len()
    }

    /// Get the number of beam elements
    pub fn num_beams(&self) -> usize {
        self.beams.len()
    }

    /// Get the number of thick shell elements
    pub fn num_thick_shells(&self) -> usize {
        self.thick_shells.len()
    }

    /// Get the total number of elements
    pub fn num_elements(&self) -> usize {
        self.num_solids() + self.num_shells() + self.num_beams() + self.num_thick_shells()
    }

    /// Calculate the bounding box of the geometry
    pub fn bounding_box(&self) -> Option<BoundingBox> {
        if self.nodes.is_empty() {
            return None;
        }

        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut min_z = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        let mut max_z = f32::MIN;

        for node in &self.nodes {
            min_x = min_x.min(node.x);
            min_y = min_y.min(node.y);
            min_z = min_z.min(node.z);
            max_x = max_x.max(node.x);
            max_y = max_y.max(node.y);
            max_z = max_z.max(node.z);
        }

        Some(BoundingBox {
            min: [min_x, min_y, min_z],
            max: [max_x, max_y, max_z],
        })
    }
}

impl Default for Geometry {
    fn default() -> Self {
        Self::new()
    }
}

/// Bounding box structure
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    /// Minimum coordinates [x, y, z]
    pub min: [f32; 3],
    /// Maximum coordinates [x, y, z]
    pub max: [f32; 3],
}

impl BoundingBox {
    /// Get the center of the bounding box
    pub fn center(&self) -> [f32; 3] {
        [
            (self.min[0] + self.max[0]) / 2.0,
            (self.min[1] + self.max[1]) / 2.0,
            (self.min[2] + self.max[2]) / 2.0,
        ]
    }

    /// Get the size of the bounding box
    pub fn size(&self) -> [f32; 3] {
        [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ]
    }

    /// Get the diagonal length of the bounding box
    pub fn diagonal(&self) -> f32 {
        let size = self.size();
        (size[0] * size[0] + size[1] * size[1] + size[2] * size[2]).sqrt()
    }
}

impl fmt::Display for Geometry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Geometry:")?;
        writeln!(f, "  Nodes: {}", self.num_nodes())?;
        writeln!(f, "  Solid Elements: {}", self.num_solids())?;
        writeln!(f, "  Shell Elements: {}", self.num_shells())?;
        writeln!(f, "  Beam Elements: {}", self.num_beams())?;
        writeln!(f, "  Thick Shell Elements: {}", self.num_thick_shells())?;
        writeln!(f, "  Total Elements: {}", self.num_elements())?;

        if let Some(bbox) = self.bounding_box() {
            writeln!(f, "  Bounding Box:")?;
            writeln!(
                f,
                "    Min: [{:.3}, {:.3}, {:.3}]",
                bbox.min[0], bbox.min[1], bbox.min[2]
            )?;
            writeln!(
                f,
                "    Max: [{:.3}, {:.3}, {:.3}]",
                bbox.max[0], bbox.max[1], bbox.max[2]
            )?;
            writeln!(
                f,
                "    Size: [{:.3}, {:.3}, {:.3}]",
                bbox.size()[0],
                bbox.size()[1],
                bbox.size()[2]
            )?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_creation() {
        let node = Node::new(1, 0.0, 0.0, 0.0);
        assert_eq!(node.id, 1);
        assert_eq!(node.position(), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn test_node_distance() {
        let node1 = Node::new(1, 0.0, 0.0, 0.0);
        let node2 = Node::new(2, 3.0, 4.0, 0.0);
        assert_eq!(node1.distance_to(&node2), 5.0);
    }

    #[test]
    fn test_solid_element_creation() {
        let nodes = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let elem = Element::new_solid(1, 1, 1, nodes).unwrap();
        assert_eq!(elem.element_type, ElementType::Solid);
        assert_eq!(elem.num_nodes(), 8);
    }

    #[test]
    fn test_solid_element_wrong_nodes() {
        let nodes = vec![1, 2, 3, 4];
        let result = Element::new_solid(1, 1, 1, nodes);
        assert!(result.is_err());
    }

    #[test]
    fn test_shell_element_creation() {
        let nodes = vec![1, 2, 3, 4];
        let elem = Element::new_shell(1, 1, 1, nodes).unwrap();
        assert_eq!(elem.element_type, ElementType::Shell);
        assert_eq!(elem.num_nodes(), 4);
    }

    #[test]
    fn test_beam_element_creation() {
        let nodes = vec![1, 2];
        let elem = Element::new_beam(1, 1, 1, nodes).unwrap();
        assert_eq!(elem.element_type, ElementType::Beam);
        assert_eq!(elem.num_nodes(), 2);
    }

    #[test]
    fn test_geometry_creation() {
        let mut geom = Geometry::new();
        assert_eq!(geom.num_nodes(), 0);
        assert_eq!(geom.num_elements(), 0);

        geom.add_node(Node::new(1, 0.0, 0.0, 0.0));
        assert_eq!(geom.num_nodes(), 1);
    }

    #[test]
    fn test_geometry_bounding_box() {
        let mut geom = Geometry::new();
        geom.add_node(Node::new(1, 0.0, 0.0, 0.0));
        geom.add_node(Node::new(2, 10.0, 20.0, 30.0));

        let bbox = geom.bounding_box().unwrap();
        assert_eq!(bbox.min, [0.0, 0.0, 0.0]);
        assert_eq!(bbox.max, [10.0, 20.0, 30.0]);
        assert_eq!(bbox.center(), [5.0, 10.0, 15.0]);
    }

    #[test]
    fn test_add_elements() {
        let mut geom = Geometry::new();

        let solid = Element::new_solid(1, 1, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        geom.add_solid(solid).unwrap();
        assert_eq!(geom.num_solids(), 1);

        let shell = Element::new_shell(2, 1, 1, vec![1, 2, 3, 4]).unwrap();
        geom.add_shell(shell).unwrap();
        assert_eq!(geom.num_shells(), 1);
    }
}
