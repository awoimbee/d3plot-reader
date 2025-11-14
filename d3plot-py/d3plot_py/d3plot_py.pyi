"""Type stubs for d3plot_py

Python bindings for reading LS-DYNA d3plot files.

This module provides Python bindings for the d3plot Rust library,
allowing efficient reading and processing of LS-DYNA d3plot output files.
"""

from typing import Any

__version__: str

class Node:
    """Represents a node in the finite element mesh.

    Attributes:
        id: Node ID
        x: X coordinate
        y: Y coordinate
        z: Z coordinate

    """

    @property
    def id(self) -> int:
        """Node ID."""

    @property
    def x(self) -> float:
        """X coordinate."""

    @property
    def y(self) -> float:
        """Y coordinate."""

    @property
    def z(self) -> float:
        """Z coordinate."""

    def position(self) -> tuple[float, float, float]:
        """Get node position as a tuple.

        Returns:
            Tuple of (x, y, z) coordinates

        """

    def distance_to(self, other: Node) -> float:
        """Calculate Euclidean distance to another node.

        Args:
            other: The other node

        Returns:
            Distance between the two nodes

        """

class Element:
    """Represents a finite element (solid, shell, beam, or thick shell).

    Attributes:
        id: Element ID
        element_type: Element type as string
        part_id: Part ID
        material_id: Material ID
        nodes: List of node IDs that define this element

    """

    @property
    def id(self) -> int:
        """Element ID."""

    @property
    def element_type(self) -> str:
        """Element type as string (e.g., 'Solid', 'Shell', 'Beam')."""

    @property
    def part_id(self) -> int:
        """Part ID."""

    @property
    def material_id(self) -> int:
        """Material ID."""

    @property
    def nodes(self) -> list[int]:
        """List of node IDs that define this element."""

    def num_nodes(self) -> int:
        """Get the number of nodes in this element.

        Returns:
            Number of nodes

        """

class Geometry:
    """Contains the geometry data of the finite element model.

    This includes all nodes and elements (solids, shells, beams, thick shells).
    """

    def num_nodes(self) -> int:
        """Get the number of nodes in the geometry.

        Returns:
            Number of nodes

        """

    def num_solids(self) -> int:
        """Get the number of solid elements.

        Returns:
            Number of solid elements

        """

    def num_shells(self) -> int:
        """Get the number of shell elements.

        Returns:
            Number of shell elements

        """

    def num_beams(self) -> int:
        """Get the number of beam elements.

        Returns:
            Number of beam elements

        """

    def num_thick_shells(self) -> int:
        """Get the number of thick shell elements.

        Returns:
            Number of thick shell elements

        """

    def nodes(self) -> list[Node]:
        """Get all nodes.

        Returns:
            List of all nodes

        """

    def node(self, index: int) -> Node:
        """Get a specific node by index.

        Args:
            index: Node index (0-based)

        Returns:
            The requested node

        Raises:
            ValueError: If index is out of bounds

        """

    def solids(self) -> list[Element]:
        """Get all solid elements.

        Returns:
            List of all solid elements

        """

    def shells(self) -> list[Element]:
        """Get all shell elements.

        Returns:
            List of all shell elements

        """

    def beams(self) -> list[Element]:
        """Get all beam elements.

        Returns:
            List of all beam elements

        """

    def bounding_box(
        self,
    ) -> tuple[tuple[float, float, float], tuple[float, float, float]] | None:
        """Get the bounding box of the geometry.

        Returns:
            Tuple of ((min_x, min_y, min_z), (max_x, max_y, max_z)) or None if no nodes

        """

class NodeData:
    """Contains node data for a specific time state.

    This includes displacements, velocities, accelerations, and temperatures.
    """

    @property
    def has_velocities(self) -> bool:
        """Whether velocity data is available."""

    @property
    def has_accelerations(self) -> bool:
        """Whether acceleration data is available."""

    @property
    def has_temperatures(self) -> bool:
        """Whether temperature data is available."""

    def num_nodes(self) -> int:
        """Get the number of nodes.

        Returns:
            Number of nodes

        """

    def displacement(self, index: int) -> tuple[float, float, float]:
        """Get displacement for a specific node.

        Args:
            index: Node index (0-based)

        Returns:
            Tuple of (x, y, z) displacement components

        Raises:
            ValueError: If index is out of bounds

        """

    def displacements(self) -> list[tuple[float, float, float]]:
        """Get all displacements.

        Returns:
            List of (x, y, z) displacement tuples for all nodes

        """

    def velocity(self, index: int) -> tuple[float, float, float] | None:
        """Get velocity for a specific node.

        Args:
            index: Node index (0-based)

        Returns:
            Tuple of (x, y, z) velocity components, or None if not available

        Raises:
            ValueError: If index is out of bounds

        """

    def velocities(self) -> list[tuple[float, float, float]] | None:
        """Get all velocities.

        Returns:
            List of (x, y, z) velocity tuples for all nodes, or None if not available

        """

    def acceleration(self, index: int) -> tuple[float, float, float] | None:
        """Get acceleration for a specific node.

        Args:
            index: Node index (0-based)

        Returns:
            Tuple of (x, y, z) acceleration components, or None if not available

        Raises:
            ValueError: If index is out of bounds

        """

    def accelerations(self) -> list[tuple[float, float, float]] | None:
        """Get all accelerations.

        Returns:
            List of (x, y, z) acceleration tuples for all nodes, or None if not available

        """

    def temperature(self, index: int) -> float | None:
        """Get temperature for a specific node.

        Args:
            index: Node index (0-based)

        Returns:
            Temperature value, or None if not available

        Raises:
            ValueError: If index is out of bounds

        """

    def temperatures(self) -> list[float] | None:
        """Get all temperatures.

        Returns:
            List of temperature values for all nodes, or None if not available

        """

class State:
    """Represents a single time state in the simulation.

    Contains node data and global variables for a specific time step.

    Attributes:
        time: Simulation time for this state
        node_data: Node data for this state

    """

    @property
    def time(self) -> float:
        """Simulation time for this state."""

    @property
    def node_data(self) -> NodeData:
        """Node data for this state."""

    def global_variables(self) -> list[float] | None:
        """Get global variables for this state.

        Returns:
            List of global variable values, or None if not available

        """

class Header:
    """Contains header information from the d3plot file.

    This includes metadata about the model such as title, element counts,
    and available data types.

    Attributes:
        title: Model title
        num_nodes: Number of nodes
        num_solids: Number of solid elements
        num_shells: Number of shell elements
        num_beams: Number of beam elements
        num_thick_shells: Number of thick shell elements
        ndim: NDIM value
        has_velocities: Whether velocity data is available
        has_accelerations: Whether acceleration data is available
        has_temperatures: Whether temperature data is available

    """

    @property
    def title(self) -> str:
        """Model title."""

    @property
    def num_nodes(self) -> int:
        """Number of nodes."""

    @property
    def num_solids(self) -> int:
        """Number of solid elements."""

    @property
    def num_shells(self) -> int:
        """Number of shell elements."""

    @property
    def num_beams(self) -> int:
        """Number of beam elements."""

    @property
    def num_thick_shells(self) -> int:
        """Number of thick shell elements."""

    @property
    def ndim(self) -> int:
        """NDIM value from header."""

    @property
    def has_velocities(self) -> bool:
        """Whether velocity data is available."""

    @property
    def has_accelerations(self) -> bool:
        """Whether acceleration data is available."""

    @property
    def has_temperatures(self) -> bool:
        """Whether temperature data is available."""

    def to_dict(self) -> dict[str, Any]:
        """Convert header to a dictionary.

        Returns:
            Dictionary containing all header information

        """

class D3plot:
    """Main class for reading LS-DYNA d3plot files.

    This class provides access to the geometry, time states, and all
    simulation data contained in d3plot files.

    Attributes:
        header: Header information
        geometry: Geometry data
        title: Model title

    """

    @staticmethod
    def open(path: str) -> D3plot:
        """Open and read a d3plot file.

        Args:
            path: Path to the d3plot file (e.g., "d3plot" or "d3plot01")

        Returns:
            D3plot object containing all the data

        Raises:
            IOError: If the file cannot be opened or read
            ValueError: If the file format is invalid
            RuntimeError: For other errors during parsing

        Example:
            >>> d3plot = D3plot.open("d3plot")
            >>> print(d3plot.num_nodes())

        """

    @property
    def header(self) -> Header:
        """Header information."""

    @property
    def geometry(self) -> Geometry:
        """Geometry data."""

    @property
    def title(self) -> str:
        """Model title."""

    def states(self) -> list[State]:
        """Get all time states.

        Returns:
            List of all time states

        """

    def state(self, index: int) -> State:
        """Get a specific state by index.

        Args:
            index: State index (0-based)

        Returns:
            The requested state

        Raises:
            ValueError: If index is out of bounds

        """

    def num_nodes(self) -> int:
        """Get the number of nodes.

        Returns:
            Number of nodes

        """

    def num_solids(self) -> int:
        """Get the number of solid elements.

        Returns:
            Number of solid elements

        """

    def num_shells(self) -> int:
        """Get the number of shell elements.

        Returns:
            Number of shell elements

        """

    def num_beams(self) -> int:
        """Get the number of beam elements.

        Returns:
            Number of beam elements

        """

    def num_states(self) -> int:
        """Get the number of time states.

        Returns:
            Number of time states

        """

    def file_paths(self) -> list[str]:
        """Get the list of file paths used.

        Returns:
            List of file paths that were read (e.g., ["d3plot", "d3plot01", "d3plot02"])

        """
