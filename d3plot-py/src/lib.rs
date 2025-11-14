//! Python bindings for d3plot-rs
//!
//! This module provides Python bindings for the d3plot Rust library using PyO3.

use pyo3::exceptions::{PyIOError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::path::PathBuf;

/// Convert D3plotError to Python exception
fn to_py_err(err: d3plot::D3plotError) -> PyErr {
    match err {
        d3plot::D3plotError::Io(e) => PyIOError::new_err(e.to_string()),
        d3plot::D3plotError::ParseError(e) => PyValueError::new_err(e),
        d3plot::D3plotError::InvalidFormat(e) => PyValueError::new_err(e),
        d3plot::D3plotError::InvalidGeometry(e) => PyValueError::new_err(e),
        d3plot::D3plotError::InvalidState(e) => PyValueError::new_err(e),
        _ => PyRuntimeError::new_err(err.to_string()),
    }
}

/// Python wrapper for Node
#[pyclass(name = "Node")]
#[derive(Clone)]
struct PyNode {
    inner: d3plot::Node,
}

#[pymethods]
impl PyNode {
    /// Node ID
    #[getter]
    fn id(&self) -> i64 {
        self.inner.id
    }

    /// X coordinate
    #[getter]
    fn x(&self) -> f32 {
        self.inner.x
    }

    /// Y coordinate
    #[getter]
    fn y(&self) -> f32 {
        self.inner.y
    }

    /// Z coordinate
    #[getter]
    fn z(&self) -> f32 {
        self.inner.z
    }

    /// Get position as a tuple (x, y, z)
    fn position(&self) -> (f32, f32, f32) {
        (self.inner.x, self.inner.y, self.inner.z)
    }

    /// Calculate distance to another node
    fn distance_to(&self, other: &PyNode) -> f32 {
        self.inner.distance_to(&other.inner)
    }

    fn __repr__(&self) -> String {
        format!(
            "Node(id={}, x={}, y={}, z={})",
            self.inner.id, self.inner.x, self.inner.y, self.inner.z
        )
    }
}

/// Python wrapper for Element
#[pyclass(name = "Element")]
#[derive(Clone)]
struct PyElement {
    inner: d3plot::Element,
}

#[pymethods]
impl PyElement {
    /// Element ID
    #[getter]
    fn id(&self) -> i64 {
        self.inner.id
    }

    /// Element type as string
    #[getter]
    fn element_type(&self) -> String {
        self.inner.element_type.to_string()
    }

    /// Part ID
    #[getter]
    fn part_id(&self) -> i32 {
        self.inner.part_id
    }

    /// Material ID
    #[getter]
    fn material_id(&self) -> i32 {
        self.inner.material_id
    }

    /// Node IDs
    #[getter]
    fn nodes(&self) -> Vec<i64> {
        self.inner.nodes.clone()
    }

    /// Number of nodes in this element
    fn num_nodes(&self) -> usize {
        self.inner.nodes.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "Element(id={}, type={}, part_id={}, material_id={}, num_nodes={})",
            self.inner.id,
            self.inner.element_type,
            self.inner.part_id,
            self.inner.material_id,
            self.inner.nodes.len()
        )
    }
}

/// Python wrapper for Geometry
#[pyclass(name = "Geometry")]
#[derive(Clone)]
struct PyGeometry {
    inner: d3plot::Geometry,
}

#[pymethods]
impl PyGeometry {
    /// Get number of nodes
    fn num_nodes(&self) -> usize {
        self.inner.num_nodes()
    }

    /// Get number of solid elements
    fn num_solids(&self) -> usize {
        self.inner.num_solids()
    }

    /// Get number of shell elements
    fn num_shells(&self) -> usize {
        self.inner.num_shells()
    }

    /// Get number of beam elements
    fn num_beams(&self) -> usize {
        self.inner.num_beams()
    }

    /// Get number of thick shell elements
    fn num_thick_shells(&self) -> usize {
        self.inner.num_thick_shells()
    }

    /// Get all nodes
    fn nodes(&self) -> Vec<PyNode> {
        self.inner
            .nodes()
            .iter()
            .map(|n| PyNode { inner: n.clone() })
            .collect()
    }

    /// Get a specific node by index
    fn node(&self, index: usize) -> PyResult<PyNode> {
        self.inner
            .nodes()
            .get(index)
            .map(|n| PyNode { inner: n.clone() })
            .ok_or_else(|| PyValueError::new_err(format!("Node index {} out of bounds", index)))
    }

    /// Get all solid elements
    fn solids(&self) -> Vec<PyElement> {
        self.inner
            .solids()
            .iter()
            .map(|e| PyElement { inner: e.clone() })
            .collect()
    }

    /// Get all shell elements
    fn shells(&self) -> Vec<PyElement> {
        self.inner
            .shells()
            .iter()
            .map(|e| PyElement { inner: e.clone() })
            .collect()
    }

    /// Get all beam elements
    fn beams(&self) -> Vec<PyElement> {
        self.inner
            .beams()
            .iter()
            .map(|e| PyElement { inner: e.clone() })
            .collect()
    }

    /// Get bounding box as ((min_x, min_y, min_z), (max_x, max_y, max_z))
    fn bounding_box(&self) -> Option<((f32, f32, f32), (f32, f32, f32))> {
        self.inner.bounding_box().map(|bbox| {
            (
                (bbox.min[0], bbox.min[1], bbox.min[2]),
                (bbox.max[0], bbox.max[1], bbox.max[2]),
            )
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "Geometry(nodes={}, solids={}, shells={}, beams={})",
            self.num_nodes(),
            self.num_solids(),
            self.num_shells(),
            self.num_beams()
        )
    }
}

/// Python wrapper for NodeData
#[pyclass(name = "NodeData")]
#[derive(Clone)]
struct PyNodeData {
    inner: d3plot::NodeData,
}

#[pymethods]
impl PyNodeData {
    /// Get number of nodes
    fn num_nodes(&self) -> usize {
        self.inner.num_nodes()
    }

    /// Get displacement for a specific node as (x, y, z)
    fn displacement(&self, index: usize) -> PyResult<(f32, f32, f32)> {
        self.inner
            .displacement(index)
            .map(|d| (d[0], d[1], d[2]))
            .ok_or_else(|| PyValueError::new_err(format!("Node index {} out of bounds", index)))
    }

    /// Get all displacements as list of tuples
    fn displacements(&self) -> Vec<(f32, f32, f32)> {
        self.inner
            .displacements
            .iter()
            .map(|d| (d[0], d[1], d[2]))
            .collect()
    }

    /// Get velocity for a specific node as (x, y, z)
    fn velocity(&self, index: usize) -> PyResult<Option<(f32, f32, f32)>> {
        Ok(self.inner.velocity(index).map(|v| (v[0], v[1], v[2])))
    }

    /// Get all velocities as list of tuples (if available)
    fn velocities(&self) -> Option<Vec<(f32, f32, f32)>> {
        self.inner
            .velocities
            .as_ref()
            .map(|vels| vels.iter().map(|v| (v[0], v[1], v[2])).collect())
    }

    /// Get acceleration for a specific node as (x, y, z)
    fn acceleration(&self, index: usize) -> PyResult<Option<(f32, f32, f32)>> {
        Ok(self.inner.acceleration(index).map(|a| (a[0], a[1], a[2])))
    }

    /// Get all accelerations as list of tuples (if available)
    fn accelerations(&self) -> Option<Vec<(f32, f32, f32)>> {
        self.inner
            .accelerations
            .as_ref()
            .map(|accs| accs.iter().map(|a| (a[0], a[1], a[2])).collect())
    }

    /// Get temperature for a specific node
    fn temperature(&self, index: usize) -> PyResult<Option<f32>> {
        Ok(self.inner.temperature(index))
    }

    /// Get all temperatures (if available)
    fn temperatures(&self) -> Option<Vec<f32>> {
        self.inner.temperatures.clone()
    }

    /// Check if velocities are available
    #[getter]
    fn has_velocities(&self) -> bool {
        self.inner.has_velocities()
    }

    /// Check if accelerations are available
    #[getter]
    fn has_accelerations(&self) -> bool {
        self.inner.has_accelerations()
    }

    /// Check if temperatures are available
    #[getter]
    fn has_temperatures(&self) -> bool {
        self.inner.has_temperatures()
    }

    fn __repr__(&self) -> String {
        format!(
            "NodeData(num_nodes={}, has_velocities={}, has_accelerations={}, has_temperatures={})",
            self.num_nodes(),
            self.has_velocities(),
            self.has_accelerations(),
            self.has_temperatures()
        )
    }
}

/// Python wrapper for State
#[pyclass(name = "State")]
#[derive(Clone)]
struct PyState {
    inner: d3plot::State,
}

#[pymethods]
impl PyState {
    /// Get the simulation time for this state
    #[getter]
    fn time(&self) -> f32 {
        self.inner.time
    }

    /// Get node data
    #[getter]
    fn node_data(&self) -> PyNodeData {
        PyNodeData {
            inner: self.inner.node_data.clone(),
        }
    }

    /// Get global variables (if available)
    fn global_variables(&self) -> Option<Vec<f32>> {
        Some(self.inner.global_data.clone()).filter(|v| !v.is_empty())
    }

    fn __repr__(&self) -> String {
        format!("State(time={})", self.inner.time)
    }
}

/// Python wrapper for Header
#[pyclass(name = "Header")]
#[derive(Clone)]
struct PyHeader {
    inner: d3plot::Header,
}

#[pymethods]
impl PyHeader {
    /// Get the title
    #[getter]
    fn title(&self) -> &str {
        self.inner.title()
    }

    /// Get the number of nodes
    #[getter]
    fn num_nodes(&self) -> i32 {
        self.inner.numnp()
    }

    /// Get the number of solid elements
    #[getter]
    fn num_solids(&self) -> i32 {
        self.inner.nel8()
    }

    /// Get the number of shell elements
    #[getter]
    fn num_shells(&self) -> i32 {
        self.inner.nel4()
    }

    /// Get the number of beam elements
    #[getter]
    fn num_beams(&self) -> i32 {
        self.inner.nel2()
    }

    /// Get the number of thick shell elements
    #[getter]
    fn num_thick_shells(&self) -> i32 {
        self.inner.nelth()
    }

    /// Get NDIM value
    #[getter]
    fn ndim(&self) -> i32 {
        self.inner.ndim()
    }

    /// Check if velocities are available
    #[getter]
    fn has_velocities(&self) -> bool {
        self.inner.has_velocities()
    }

    /// Check if accelerations are available
    #[getter]
    fn has_accelerations(&self) -> bool {
        self.inner.has_accelerations()
    }

    /// Check if temperatures are available
    #[getter]
    fn has_temperatures(&self) -> bool {
        self.inner.has_temperatures()
    }

    /// Get header as a dictionary
    fn to_dict(&self, py: Python) -> PyResult<PyObject> {
        let dict = PyDict::new_bound(py);
        dict.set_item("title", self.inner.title())?;
        dict.set_item("num_nodes", self.inner.numnp())?;
        dict.set_item("num_solids", self.inner.nel8())?;
        dict.set_item("num_shells", self.inner.nel4())?;
        dict.set_item("num_beams", self.inner.nel2())?;
        dict.set_item("num_thick_shells", self.inner.nelth())?;
        dict.set_item("ndim", self.inner.ndim())?;
        dict.set_item("has_velocities", self.inner.has_velocities())?;
        dict.set_item("has_accelerations", self.inner.has_accelerations())?;
        dict.set_item("has_temperatures", self.inner.has_temperatures())?;
        Ok(dict.into())
    }

    fn __repr__(&self) -> String {
        format!(
            "Header(title='{}', num_nodes={}, num_solids={}, num_shells={}, num_beams={})",
            self.inner.title(),
            self.inner.numnp(),
            self.inner.nel8(),
            self.inner.nel4(),
            self.inner.nel2()
        )
    }
}

/// Main D3plot Python class
#[pyclass(name = "D3plot")]
struct PyD3plot {
    inner: d3plot::D3plot,
}

#[pymethods]
impl PyD3plot {
    /// Open and read a d3plot file
    ///
    /// Args:
    ///     path: Path to the d3plot file
    ///
    /// Returns:
    ///     D3plot object
    ///
    /// Example:
    ///     >>> d3plot = D3plot.open("d3plot")
    ///     >>> print(d3plot.num_nodes())
    #[staticmethod]
    fn open(path: String) -> PyResult<Self> {
        let inner = d3plot::D3plot::open(PathBuf::from(path)).map_err(to_py_err)?;
        Ok(PyD3plot { inner })
    }

    /// Get the header
    #[getter]
    fn header(&self) -> PyHeader {
        PyHeader {
            inner: self.inner.header().clone(),
        }
    }

    /// Get the geometry
    #[getter]
    fn geometry(&self) -> PyGeometry {
        PyGeometry {
            inner: self.inner.geometry().clone(),
        }
    }

    /// Get all states
    fn states(&self) -> Vec<PyState> {
        self.inner
            .states()
            .iter()
            .map(|s| PyState { inner: s.clone() })
            .collect()
    }

    /// Get a specific state by index
    fn state(&self, index: usize) -> PyResult<PyState> {
        self.inner
            .state(index)
            .map(|s| PyState { inner: s.clone() })
            .ok_or_else(|| PyValueError::new_err(format!("State index {} out of bounds", index)))
    }

    /// Get the number of nodes
    fn num_nodes(&self) -> usize {
        self.inner.num_nodes()
    }

    /// Get the number of solid elements
    fn num_solids(&self) -> usize {
        self.inner.num_solids()
    }

    /// Get the number of shell elements
    fn num_shells(&self) -> usize {
        self.inner.num_shells()
    }

    /// Get the number of beam elements
    fn num_beams(&self) -> usize {
        self.inner.num_beams()
    }

    /// Get the number of states (time steps)
    fn num_states(&self) -> usize {
        self.inner.num_states()
    }

    /// Get the file paths used
    fn file_paths(&self) -> Vec<String> {
        self.inner
            .file_paths()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    /// Get the title
    #[getter]
    fn title(&self) -> &str {
        self.inner.title()
    }

    fn __repr__(&self) -> String {
        format!(
            "D3plot(title='{}', num_nodes={}, num_states={})",
            self.inner.title(),
            self.inner.num_nodes(),
            self.inner.num_states()
        )
    }
}

/// Python module for d3plot
#[pymodule]
fn d3plot_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyD3plot>()?;
    m.add_class::<PyHeader>()?;
    m.add_class::<PyGeometry>()?;
    m.add_class::<PyNode>()?;
    m.add_class::<PyElement>()?;
    m.add_class::<PyState>()?;
    m.add_class::<PyNodeData>()?;

    m.add("__version__", env!("CARGO_PKG_VERSION"))?;

    Ok(())
}
