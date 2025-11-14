import numpy as np
import pytest


def test_node_positions_array(d3plot):
    """Test getting node positions as NumPy array."""
    geometry = d3plot.geometry

    if geometry.num_nodes() == 0:
        pytest.skip("No nodes in test file")

    positions = geometry.node_positions()

    # Check it's a NumPy array
    assert isinstance(positions, np.ndarray)

    # Check shape
    assert positions.shape == (geometry.num_nodes(), 3)

    # Check dtype
    assert positions.dtype == np.float32

    # Verify data matches individual node access
    nodes = geometry.nodes()
    if len(nodes) > 0:
        first_node = nodes[0]
        np.testing.assert_array_equal(
            positions[0],
            [first_node.x, first_node.y, first_node.z],
        )


def test_node_ids_array(d3plot):
    """Test getting node IDs as NumPy array."""
    geometry = d3plot.geometry

    if geometry.num_nodes() == 0:
        pytest.skip("No nodes in test file")

    node_ids = geometry.node_ids()

    # Check it's a NumPy array
    assert isinstance(node_ids, np.ndarray)

    # Check shape
    assert node_ids.shape == (geometry.num_nodes(),)

    # Check dtype
    assert node_ids.dtype == np.int64

    # Verify data matches individual node access
    nodes = geometry.nodes()
    if len(nodes) > 0:
        assert node_ids[0] == nodes[0].id


def test_shell_ids_array(d3plot):
    """Test getting shell element IDs as NumPy array."""
    geometry = d3plot.geometry

    if geometry.num_shells() == 0:
        pytest.skip("No shell elements in test file")

    shell_ids = geometry.shell_ids()

    # Check it's a NumPy array
    assert isinstance(shell_ids, np.ndarray)

    # Check shape
    assert shell_ids.shape == (geometry.num_shells(),)

    # Check dtype
    assert shell_ids.dtype == np.int64


def test_solid_ids_array(d3plot):
    """Test getting solid element IDs as NumPy array."""
    geometry = d3plot.geometry

    if geometry.num_solids() == 0:
        pytest.skip("No solid elements in test file")

    solid_ids = geometry.solid_ids()

    # Check it's a NumPy array
    assert isinstance(solid_ids, np.ndarray)

    # Check shape
    assert solid_ids.shape == (geometry.num_solids(),)

    # Check dtype
    assert solid_ids.dtype == np.int64


def test_beam_ids_array(d3plot):
    """Test getting beam element IDs as NumPy array."""
    geometry = d3plot.geometry

    if geometry.num_beams() == 0:
        pytest.skip("No beam elements in test file")

    beam_ids = geometry.beam_ids()

    # Check it's a NumPy array
    assert isinstance(beam_ids, np.ndarray)

    # Check shape
    assert beam_ids.shape == (geometry.num_beams(),)

    # Check dtype
    assert beam_ids.dtype == np.int64


def test_shell_connectivity(d3plot):
    """Test getting shell connectivity as NumPy arrays."""
    geometry = d3plot.geometry

    if geometry.num_shells() == 0:
        pytest.skip("No shell elements in test file")

    connectivity = geometry.shell_connectivity()

    # Check it's a list
    assert isinstance(connectivity, list)

    # Check length matches number of shells
    assert len(connectivity) == geometry.num_shells()

    # Check each element is a NumPy array
    if len(connectivity) > 0:
        first_conn = connectivity[0]
        assert isinstance(first_conn, np.ndarray)
        assert first_conn.dtype == np.int64

        # Verify data matches individual element access
        shells = geometry.shells()
        np.testing.assert_array_equal(first_conn, shells[0].nodes)


def test_solid_connectivity(d3plot):
    """Test getting solid connectivity as NumPy arrays."""
    geometry = d3plot.geometry

    if geometry.num_solids() == 0:
        pytest.skip("No solid elements in test file")

    connectivity = geometry.solid_connectivity()

    # Check it's a list
    assert isinstance(connectivity, list)

    # Check length matches number of solids
    assert len(connectivity) == geometry.num_solids()

    # Check each element is a NumPy array
    if len(connectivity) > 0:
        first_conn = connectivity[0]
        assert isinstance(first_conn, np.ndarray)
        assert first_conn.dtype == np.int64


def test_displacements_array(d3plot):
    """Test getting displacements as NumPy array."""
    states = d3plot.states()

    if len(states) == 0:
        pytest.skip("No states in test file")

    node_data = states[0].node_data

    if node_data.num_nodes() == 0:
        pytest.skip("No node data in test file")

    displacements = node_data.displacements_array()

    # Check it's a NumPy array
    assert isinstance(displacements, np.ndarray)

    # Check shape
    assert displacements.shape == (node_data.num_nodes(), 3)

    # Check dtype
    assert displacements.dtype == np.float32

    # Verify data matches individual access
    disp_tuple = node_data.displacement(0)
    np.testing.assert_array_equal(displacements[0], disp_tuple)

    # Test we can compute magnitudes
    magnitudes = np.linalg.norm(displacements, axis=1)
    assert magnitudes.shape == (node_data.num_nodes(),)


def test_velocities_array(d3plot):
    """Test getting velocities as NumPy array."""
    states = d3plot.states()

    if len(states) == 0:
        pytest.skip("No states in test file")

    node_data = states[0].node_data

    if not node_data.has_velocities:
        pytest.skip("No velocity data in test file")

    velocities = node_data.velocities_array()

    # Check it's a NumPy array (not None)
    assert velocities is not None
    assert isinstance(velocities, np.ndarray)

    # Check shape
    assert velocities.shape == (node_data.num_nodes(), 3)

    # Check dtype
    assert velocities.dtype == np.float32

    # Test we can compute speeds
    speeds = np.linalg.norm(velocities, axis=1)
    assert speeds.shape == (node_data.num_nodes(),)


def test_accelerations_array(d3plot):
    """Test getting accelerations as NumPy array."""
    states = d3plot.states()

    if len(states) == 0:
        pytest.skip("No states in test file")

    node_data = states[0].node_data

    if not node_data.has_accelerations:
        pytest.skip("No acceleration data in test file")

    accelerations = node_data.accelerations_array()

    # Check it's a NumPy array (not None)
    assert accelerations is not None
    assert isinstance(accelerations, np.ndarray)

    # Check shape
    assert accelerations.shape == (node_data.num_nodes(), 3)

    # Check dtype
    assert accelerations.dtype == np.float32


def test_temperatures_array(d3plot):
    """Test getting temperatures as NumPy array."""
    states = d3plot.states()

    if len(states) == 0:
        pytest.skip("No states in test file")

    node_data = states[0].node_data

    if not node_data.has_temperatures:
        pytest.skip("No temperature data in test file")

    temperatures = node_data.temperatures_array()

    # Check it's a NumPy array (not None)
    assert temperatures is not None
    assert isinstance(temperatures, np.ndarray)

    # Check shape
    assert temperatures.shape == (node_data.num_nodes(),)

    # Check dtype
    assert temperatures.dtype == np.float32


def test_global_variables_array(d3plot):
    """Test getting global variables as NumPy array."""
    states = d3plot.states()

    if len(states) == 0:
        pytest.skip("No states in test file")

    global_vars = states[0].global_variables_array()

    if global_vars is None:
        pytest.skip("No global variables in test file")

    # Check it's a NumPy array
    assert isinstance(global_vars, np.ndarray)

    # Check dtype
    assert global_vars.dtype == np.float32

    # Should be 1D
    assert len(global_vars.shape) == 1


def test_bounding_box_computation(d3plot):
    """Test computing bounding box using NumPy arrays."""
    geometry = d3plot.geometry

    if geometry.num_nodes() == 0:
        pytest.skip("No nodes in test file")

    positions = geometry.node_positions()

    # Compute bounding box using NumPy
    min_coords = positions.min(axis=0)
    max_coords = positions.max(axis=0)

    # Compare with built-in bounding box
    bbox = geometry.bounding_box()
    if bbox is not None:
        (min_x, min_y, min_z), (max_x, max_y, max_z) = bbox
        np.testing.assert_allclose(min_coords, [min_x, min_y, min_z], rtol=1e-6)
        np.testing.assert_allclose(max_coords, [max_x, max_y, max_z], rtol=1e-6)


def test_multiple_states_numpy(d3plot):
    """Test processing multiple states with NumPy arrays."""
    states = d3plot.states()

    if len(states) < 2:
        pytest.skip("Need at least 2 states for this test")

    # Collect displacements from all states
    all_displacements = []
    for state in states:
        node_data = state.node_data
        if node_data.num_nodes() > 0:
            disps = node_data.displacements_array()
            all_displacements.append(disps)

    if len(all_displacements) < 2:
        pytest.skip("Need displacement data in multiple states")

    # Stack into 3D array (time, nodes, xyz)
    displacement_history = np.stack(all_displacements)

    # Should be 3D
    assert len(displacement_history.shape) == 3
    assert displacement_history.shape[0] == len(all_displacements)
    assert displacement_history.shape[2] == 3

    # Compute max displacement over time for each node
    max_displacements = np.max(np.linalg.norm(displacement_history, axis=2), axis=0)
    assert max_displacements.shape == (displacement_history.shape[1],)


def test_numpy_advanced_operations(d3plot):
    """Test advanced NumPy operations on d3plot data."""
    geometry = d3plot.geometry
    states = d3plot.states()

    if geometry.num_nodes() == 0 or len(states) == 0:
        pytest.skip("Need nodes and states for this test")

    # Get initial positions
    positions = geometry.node_positions()

    # Get displacements
    displacements = states[0].node_data.displacements_array()

    # Compute deformed positions
    deformed_positions = positions + displacements

    assert deformed_positions.shape == positions.shape

    # Compute displacement magnitudes
    disp_magnitudes = np.linalg.norm(displacements, axis=1)

    # Find node with maximum displacement
    max_disp_idx = np.argmax(disp_magnitudes)
    max_disp_value = disp_magnitudes[max_disp_idx]

    assert max_disp_value >= 0
    assert 0 <= max_disp_idx < geometry.num_nodes()

    # Compute centroid of deformed mesh
    centroid = np.mean(deformed_positions, axis=0)
    assert centroid.shape == (3,)
