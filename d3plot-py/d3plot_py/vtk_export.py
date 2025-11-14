"""VTK export functionality for d3plot-py library.

This module provides a function to convert d3plot data to VTK datasets
for visualization in ParaView, VisIt, or other VTK-compatible tools.
"""

import numpy as np
from vtkmodules.util import numpy_support
from vtkmodules.vtkCommonCore import vtkFloatArray, vtkPoints
from vtkmodules.vtkCommonDataModel import (
    VTK_HEXAHEDRON,
    VTK_LINE,
    VTK_QUAD,
    vtkHexahedron,
    vtkLine,
    vtkQuad,
    vtkUnstructuredGrid,
)

from d3plot_py import D3plot


def d3plot_to_vtk(d3plot: D3plot) -> list[vtkUnstructuredGrid]:
    """Convert a D3plot object to a list of VTK unstructured grids (one per time state).

    Args:
        d3plot: D3plot object containing the simulation data

    Returns:
        List of VTK unstructured grids, one for each time state

    Example:
        >>> d3plot = D3plot.open("d3plot")
        >>> grids = d3plot_to_vtk(d3plot)
        >>> # Write first state to file
        >>> writer = vtk.vtkXMLUnstructuredGridWriter()
        >>> writer.SetFileName("output_0000.vtu")
        >>> writer.SetInputData(grids[0])
        >>> writer.Write()

    """
    # Get geometry (shared across all states)
    geometry = d3plot.geometry
    nodes = geometry.nodes()
    num_nodes = len(nodes)

    # Build node ID to index mapping for element connectivity
    node_id_to_index = {node.id: i for i, node in enumerate(nodes)}

    # Collect all elements with their types
    all_elements = []
    all_vtk_types = []

    # Add shells (4-node quads)
    for shell in geometry.shells():
        all_elements.append(shell)
        all_vtk_types.append(VTK_QUAD)

    # Add solids (8-node bricks)
    for solid in geometry.solids():
        all_elements.append(solid)
        all_vtk_types.append(VTK_HEXAHEDRON)

    # Add beams (2-node lines)
    for beam in geometry.beams():
        all_elements.append(beam)
        all_vtk_types.append(VTK_LINE)

    num_cells = len(all_elements)

    # Pre-compute element data (shared across all states)
    element_ids = np.zeros(num_cells, dtype=np.int64)
    part_ids = np.zeros(num_cells, dtype=np.int32)
    material_ids = np.zeros(num_cells, dtype=np.int32)

    for i, element in enumerate(all_elements):
        element_ids[i] = element.id
        part_ids[i] = element.part_id
        material_ids[i] = element.material_id

    # Process each time state
    grids = []
    num_states = d3plot.num_states()

    for state_index in range(num_states):
        state = d3plot.state(state_index)

        # Create VTK unstructured grid
        ugrid = vtkUnstructuredGrid()

        # Build points (nodes)
        points = vtkPoints()
        points.SetNumberOfPoints(num_nodes)

        node_id_array = np.zeros(num_nodes, dtype=np.int64)

        for i, node in enumerate(nodes):
            points.SetPoint(i, node.x, node.y, node.z)
            node_id_array[i] = node.id

        ugrid.SetPoints(points)

        # Add node IDs as point data
        node_id_vtk = numpy_support.numpy_to_vtk(node_id_array, deep=True)
        node_id_vtk.SetName("NodeID")
        ugrid.GetPointData().AddArray(node_id_vtk)

        # Insert cells
        for i, (element, vtk_type) in enumerate(zip(all_elements, all_vtk_types)):
            # Map node IDs to node indices, filtering out invalid node IDs (<=0 are placeholders)
            node_indices = [node_id_to_index[nid] for nid in element.nodes]

            # Create VTK cell
            if vtk_type == VTK_LINE:
                cell = vtkLine()
            elif vtk_type == VTK_QUAD:
                cell = vtkQuad()
            elif vtk_type == VTK_HEXAHEDRON:
                cell = vtkHexahedron()
            else:
                continue

            # Set point IDs for the cell
            for j, idx in enumerate(node_indices):
                cell.GetPointIds().SetId(j, idx)

            ugrid.InsertNextCell(cell.GetCellType(), cell.GetPointIds())

        # Add element data as cell data
        element_id_vtk = numpy_support.numpy_to_vtk(element_ids, deep=True)
        element_id_vtk.SetName("ElementID")
        ugrid.GetCellData().AddArray(element_id_vtk)

        part_id_vtk = numpy_support.numpy_to_vtk(part_ids, deep=True)
        part_id_vtk.SetName("PartID")
        ugrid.GetCellData().AddArray(part_id_vtk)

        material_id_vtk = numpy_support.numpy_to_vtk(material_ids, deep=True)
        material_id_vtk.SetName("MaterialID")
        ugrid.GetCellData().AddArray(material_id_vtk)

        # Add nodal data from the state
        node_data = state.node_data

        # Add displacements
        displacements = np.array(node_data.displacements(), dtype=np.float32)
        disp_vtk = numpy_support.numpy_to_vtk(displacements, deep=True)
        disp_vtk.SetName("Displacement")
        disp_vtk.SetNumberOfComponents(3)
        ugrid.GetPointData().AddArray(disp_vtk)

        # Add displacement magnitude
        disp_mag = np.linalg.norm(displacements, axis=1)
        disp_mag_vtk = numpy_support.numpy_to_vtk(disp_mag, deep=True)
        disp_mag_vtk.SetName("DisplacementMagnitude")
        ugrid.GetPointData().AddArray(disp_mag_vtk)

        # Add velocities if available
        if node_data.has_velocities:
            velocities_data = node_data.velocities()
            if velocities_data is not None:
                velocities = np.array(velocities_data, dtype=np.float32)
                vel_vtk = numpy_support.numpy_to_vtk(velocities, deep=True)
                vel_vtk.SetName("Velocity")
                vel_vtk.SetNumberOfComponents(3)
                ugrid.GetPointData().AddArray(vel_vtk)

                # Add velocity magnitude
                vel_mag = np.linalg.norm(velocities, axis=1)
                vel_mag_vtk = numpy_support.numpy_to_vtk(vel_mag, deep=True)
                vel_mag_vtk.SetName("VelocityMagnitude")
                ugrid.GetPointData().AddArray(vel_mag_vtk)

        # Add accelerations if available
        if node_data.has_accelerations:
            accelerations_data = node_data.accelerations()
            if accelerations_data is not None:
                accelerations = np.array(accelerations_data, dtype=np.float32)
                acc_vtk = numpy_support.numpy_to_vtk(accelerations, deep=True)
                acc_vtk.SetName("Acceleration")
                acc_vtk.SetNumberOfComponents(3)
                ugrid.GetPointData().AddArray(acc_vtk)

                # Add acceleration magnitude
                acc_mag = np.linalg.norm(accelerations, axis=1)
                acc_mag_vtk = numpy_support.numpy_to_vtk(acc_mag, deep=True)
                acc_mag_vtk.SetName("AccelerationMagnitude")
                ugrid.GetPointData().AddArray(acc_mag_vtk)

        # Add temperatures if available
        if node_data.has_temperatures:
            temperatures_data = node_data.temperatures()
            if temperatures_data is not None:
                temperatures = np.array(temperatures_data, dtype=np.float32)
                temp_vtk = numpy_support.numpy_to_vtk(temperatures, deep=True)
                temp_vtk.SetName("Temperature")
                ugrid.GetPointData().AddArray(temp_vtk)

        # Add time as field data
        time_array = vtkFloatArray()
        time_array.SetName("TimeValue")
        time_array.SetNumberOfTuples(1)
        time_array.SetValue(0, state.time)
        ugrid.GetFieldData().AddArray(time_array)

        grids.append(ugrid)

    return grids
