def test_open_file(d3plot):
    """Test that d3plot file can be opened."""
    assert d3plot is not None


def test_basic_info(d3plot):
    """Test reading basic information."""
    assert d3plot.title is not None
    assert d3plot.num_nodes() >= 0
    assert d3plot.num_states() >= 0
    assert d3plot.num_shells() >= 0
    assert d3plot.num_solids() >= 0
    assert d3plot.num_beams() >= 0


def test_header(d3plot):
    """Test reading header information."""
    header = d3plot.header
    assert header is not None
    assert hasattr(header, "ndim")
    assert hasattr(header, "has_velocities")
    assert hasattr(header, "has_accelerations")
    assert hasattr(header, "has_temperatures")

    header_dict = header.to_dict()
    assert isinstance(header_dict, dict)
    assert len(header_dict) > 0


def test_geometry(d3plot):
    """Test reading geometry."""
    geometry = d3plot.geometry
    assert geometry is not None
    assert geometry.num_nodes() >= 0
    assert geometry.num_shells() >= 0


def test_bounding_box(d3plot):
    """Test geometry bounding box calculation."""
    geometry = d3plot.geometry
    bbox = geometry.bounding_box()

    if geometry.num_nodes() > 0:
        assert bbox is not None
        (min_x, min_y, min_z), (max_x, max_y, max_z) = bbox
        assert max_x >= min_x
        assert max_y >= min_y
        assert max_z >= min_z


def test_nodes(d3plot):
    """Test reading node data."""
    geometry = d3plot.geometry
    nodes = geometry.nodes()

    if len(nodes) > 0:
        first_node = nodes[0]
        assert hasattr(first_node, "id")
        assert hasattr(first_node, "x")
        assert hasattr(first_node, "y")
        assert hasattr(first_node, "z")

        pos = first_node.position()
        assert len(pos) == 3

        if len(nodes) > 1:
            dist = first_node.distance_to(nodes[1])
            assert dist >= 0


def test_shell_elements(d3plot):
    """Test reading shell elements."""
    geometry = d3plot.geometry
    shells = geometry.shells()

    if len(shells) > 0:
        first_shell = shells[0]
        assert hasattr(first_shell, "id")
        assert hasattr(first_shell, "element_type")
        assert hasattr(first_shell, "part_id")
        assert hasattr(first_shell, "material_id")
        assert hasattr(first_shell, "nodes")
        assert first_shell.num_nodes() > 0


def test_solid_elements(d3plot):
    """Test reading solid elements."""
    geometry = d3plot.geometry
    solids = geometry.solids()
    assert isinstance(solids, list)


def test_beam_elements(d3plot):
    """Test reading beam elements."""
    geometry = d3plot.geometry
    beams = geometry.beams()
    assert isinstance(beams, list)


def test_states(d3plot):
    """Test reading state data."""
    states = d3plot.states()
    assert len(states) >= 0

    if len(states) > 0:
        first_state = states[0]
        assert hasattr(first_state, "time")
        assert first_state.time >= 0


def test_node_state_data(d3plot):
    """Test reading node state data."""
    states = d3plot.states()

    if len(states) > 0:
        first_state = states[0]
        node_data = first_state.node_data

        assert node_data.num_nodes() >= 0
        assert hasattr(node_data, "has_velocities")
        assert hasattr(node_data, "has_accelerations")
        assert hasattr(node_data, "has_temperatures")

        if node_data.num_nodes() > 0:
            disp = node_data.displacement(0)
            assert len(disp) == 3


def test_velocities(d3plot):
    """Test reading velocity data if available."""
    states = d3plot.states()

    if len(states) > 0:
        node_data = states[0].node_data

        if node_data.has_velocities and node_data.num_nodes() > 0:
            vel = node_data.velocity(0)
            assert vel is not None
            assert len(vel) == 3


def test_accelerations(d3plot):
    """Test reading acceleration data if available."""
    states = d3plot.states()

    if len(states) > 0:
        node_data = states[0].node_data

        if node_data.has_accelerations and node_data.num_nodes() > 0:
            acc = node_data.acceleration(0)
            assert acc is not None
            assert len(acc) == 3


def test_global_variables(d3plot):
    """Test reading global variables."""
    states = d3plot.states()

    if len(states) > 0:
        global_vars = states[0].global_variables()
        assert global_vars is not None


def test_bulk_data_access(d3plot):
    """Test bulk data access methods."""
    states = d3plot.states()

    if len(states) > 0:
        node_data = states[0].node_data

        if node_data.num_nodes() > 0:
            all_disps = node_data.displacements()
            assert len(all_disps) == node_data.num_nodes()

            if node_data.has_velocities:
                all_vels = node_data.velocities()
                if all_vels:
                    assert len(all_vels) == node_data.num_nodes()

            if node_data.has_accelerations:
                all_accs = node_data.accelerations()
                if all_accs:
                    assert len(all_accs) == node_data.num_nodes()


def test_file_paths(d3plot):
    """Test retrieving file paths."""
    file_paths = d3plot.file_paths()
    assert isinstance(file_paths, list)
    assert len(file_paths) > 0


def test_repr_methods(d3plot):
    """Test __repr__ methods for all objects."""
    # D3plot repr
    repr_str = repr(d3plot)
    assert isinstance(repr_str, str)
    assert len(repr_str) > 0

    # Header repr
    header_repr = repr(d3plot.header)
    assert isinstance(header_repr, str)

    # Geometry repr
    geom_repr = repr(d3plot.geometry)
    assert isinstance(geom_repr, str)

    # Node repr
    nodes = d3plot.geometry.nodes()
    if len(nodes) > 0:
        node_repr = repr(nodes[0])
        assert isinstance(node_repr, str)

    # Element repr
    shells = d3plot.geometry.shells()
    if len(shells) > 0:
        shell_repr = repr(shells[0])
        assert isinstance(shell_repr, str)

    # State repr
    states = d3plot.states()
    if len(states) > 0:
        state_repr = repr(states[0])
        assert isinstance(state_repr, str)

        node_data_repr = repr(states[0].node_data)
        assert isinstance(node_data_repr, str)
