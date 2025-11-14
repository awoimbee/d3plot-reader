"""Tests for VTK export functionality."""

from d3plot_py.vtk_export import d3plot_to_vtk


def test_d3plot_to_vtk_returns_list(d3plot):
    """Test that d3plot_to_vtk returns a list of grids."""
    grids = d3plot_to_vtk(d3plot)
    assert isinstance(grids, list)
    assert len(grids) > 0


def test_d3plot_to_vtk_grid_count_matches_states(d3plot):
    """Test that the number of grids matches the number of states."""
    grids = d3plot_to_vtk(d3plot)
    assert len(grids) == d3plot.num_states()


def test_d3plot_to_vtk_grid_has_points(d3plot):
    """Test that each grid has points (nodes)."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        assert grid.GetNumberOfPoints() > 0
        assert grid.GetNumberOfPoints() == d3plot.num_nodes()


def test_d3plot_to_vtk_grid_has_cells(d3plot):
    """Test that each grid has cells (elements)."""
    grids = d3plot_to_vtk(d3plot)

    expected_cells = d3plot.num_shells() + d3plot.num_solids() + d3plot.num_beams()

    for grid in grids:
        assert grid.GetNumberOfCells() > 0
        assert grid.GetNumberOfCells() == expected_cells


def test_d3plot_to_vtk_has_node_ids(d3plot):
    """Test that grids have NodeID point data."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        point_data = grid.GetPointData()
        node_id_array = point_data.GetArray("NodeID")
        assert node_id_array is not None
        assert node_id_array.GetNumberOfTuples() == grid.GetNumberOfPoints()


def test_d3plot_to_vtk_has_element_ids(d3plot):
    """Test that grids have ElementID cell data."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        cell_data = grid.GetCellData()
        element_id_array = cell_data.GetArray("ElementID")
        assert element_id_array is not None
        assert element_id_array.GetNumberOfTuples() == grid.GetNumberOfCells()


def test_d3plot_to_vtk_has_part_ids(d3plot):
    """Test that grids have PartID cell data."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        cell_data = grid.GetCellData()
        part_id_array = cell_data.GetArray("PartID")
        assert part_id_array is not None
        assert part_id_array.GetNumberOfTuples() == grid.GetNumberOfCells()


def test_d3plot_to_vtk_has_displacements(d3plot):
    """Test that grids have Displacement point data."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        point_data = grid.GetPointData()
        disp_array = point_data.GetArray("Displacement")
        assert disp_array is not None
        assert disp_array.GetNumberOfComponents() == 3
        assert disp_array.GetNumberOfTuples() == grid.GetNumberOfPoints()


def test_d3plot_to_vtk_has_displacement_magnitude(d3plot):
    """Test that grids have DisplacementMagnitude point data."""
    grids = d3plot_to_vtk(d3plot)

    for grid in grids:
        point_data = grid.GetPointData()
        disp_mag_array = point_data.GetArray("DisplacementMagnitude")
        assert disp_mag_array is not None
        assert disp_mag_array.GetNumberOfTuples() == grid.GetNumberOfPoints()


def test_d3plot_to_vtk_has_time_values(d3plot):
    """Test that grids have TimeValue field data."""
    grids = d3plot_to_vtk(d3plot)
    states = d3plot.states()

    for i, grid in enumerate(grids):
        field_data = grid.GetFieldData()
        time_array = field_data.GetArray("TimeValue")
        assert time_array is not None
        assert time_array.GetNumberOfTuples() == 1

        # Check that time matches the state time
        time_value = time_array.GetValue(0)
        assert time_value == states[i].time


def test_d3plot_to_vtk_velocities_if_available(d3plot):
    """Test that grids have Velocity data if available."""
    grids = d3plot_to_vtk(d3plot)
    states = d3plot.states()

    if len(states) > 0 and states[0].node_data.has_velocities:
        for grid in grids:
            point_data = grid.GetPointData()
            vel_array = point_data.GetArray("Velocity")
            assert vel_array is not None
            assert vel_array.GetNumberOfComponents() == 3
