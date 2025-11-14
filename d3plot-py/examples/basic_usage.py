#!/usr/bin/env python3
"""
Basic usage example for d3plot-py library.

This script demonstrates how to read and access data from LS-DYNA d3plot files.
"""

import sys
from d3plot_py import D3plot


def print_separator(title=""):
    """Print a separator line with optional title."""
    if title:
        print(f"\n{'='*60}")
        print(f"  {title}")
        print('='*60)
    else:
        print('-'*60)


def main():
    if len(sys.argv) < 2:
        print("Usage: python basic_usage.py <path_to_d3plot>")
        print("\nExample: python basic_usage.py ../data/d3plot")
        sys.exit(1)

    d3plot_path = sys.argv[1]

    print(f"Opening d3plot file: {d3plot_path}")

    try:
        # Open the d3plot file
        d3plot = D3plot.open(d3plot_path)

        # Basic information
        print_separator("Basic Information")
        print(f"Title: {d3plot.title}")
        print(f"Number of nodes: {d3plot.num_nodes()}")
        print(f"Number of solid elements: {d3plot.num_solids()}")
        print(f"Number of shell elements: {d3plot.num_shells()}")
        print(f"Number of beam elements: {d3plot.num_beams()}")
        print(f"Number of time steps: {d3plot.num_states()}")
        print(f"Files used: {', '.join(d3plot.file_paths())}")

        # Header information
        print_separator("Header Information")
        header = d3plot.header
        header_dict = header.to_dict()
        for key, value in header_dict.items():
            print(f"{key:20s}: {value}")

        # Geometry information
        print_separator("Geometry Information")
        geometry = d3plot.geometry
        print(f"Number of nodes: {geometry.num_nodes()}")
        print(f"Number of solid elements: {geometry.num_solids()}")
        print(f"Number of shell elements: {geometry.num_shells()}")
        print(f"Number of beam elements: {geometry.num_beams()}")
        print(f"Number of thick shells: {geometry.num_thick_shells()}")

        # Bounding box
        bbox_min, bbox_max = geometry.bounding_box()
        print(f"\nBounding box:")
        print(f"  Min: ({bbox_min[0]:.3f}, {bbox_min[1]:.3f}, {bbox_min[2]:.3f})")
        print(f"  Max: ({bbox_max[0]:.3f}, {bbox_max[1]:.3f}, {bbox_max[2]:.3f})")

        # Sample nodes
        print_separator("Sample Nodes (first 5)")
        nodes = geometry.nodes()
        for i, node in enumerate(nodes[:5]):
            print(f"Node {node.id}: ({node.x:.6f}, {node.y:.6f}, {node.z:.6f})")

        if len(nodes) > 5:
            print(f"... and {len(nodes) - 5} more nodes")

        # Sample elements
        if geometry.num_shells() > 0:
            print_separator("Sample Shell Elements (first 3)")
            shells = geometry.shells()
            for i, shell in enumerate(shells[:3]):
                print(f"Shell {shell.id}:")
                print(f"  Type: {shell.element_type}")
                print(f"  Part ID: {shell.part_id}")
                print(f"  Material ID: {shell.material_id}")
                print(f"  Nodes: {shell.nodes}")

            if len(shells) > 3:
                print(f"... and {len(shells) - 3} more shells")

        if geometry.num_solids() > 0:
            print_separator("Sample Solid Elements (first 3)")
            solids = geometry.solids()
            for i, solid in enumerate(solids[:3]):
                print(f"Solid {solid.id}:")
                print(f"  Type: {solid.element_type}")
                print(f"  Part ID: {solid.part_id}")
                print(f"  Material ID: {solid.material_id}")
                print(f"  Nodes: {solid.nodes}")

            if len(solids) > 3:
                print(f"... and {len(solids) - 3} more solids")

        # State information
        print_separator("State Information")
        states = d3plot.states()
        print(f"Total number of states: {len(states)}")

        if states:
            print("\nTime step summary:")
            for i, state in enumerate(states[:10]):  # Show first 10
                print(f"  State {i:3d}: time = {state.time:.6e} s")

            if len(states) > 10:
                print(f"  ... and {len(states) - 10} more states")

            # Detailed info for first state
            print_separator("First State Details")
            first_state = states[0]
            print(f"Time: {first_state.time}")

            node_data = first_state.node_data
            print(f"\nNode data:")
            print(f"  Number of nodes: {node_data.num_nodes()}")
            print(f"  Has velocities: {node_data.has_velocities}")
            print(f"  Has accelerations: {node_data.has_accelerations}")
            print(f"  Has temperatures: {node_data.has_temperatures}")

            # Sample displacements
            print("\nSample displacements (first 3 nodes):")
            for i in range(min(3, node_data.num_nodes())):
                disp = node_data.displacement(i)
                print(f"  Node {i}: ({disp[0]:.6e}, {disp[1]:.6e}, {disp[2]:.6e})")

            # Sample velocities if available
            if node_data.has_velocities:
                print("\nSample velocities (first 3 nodes):")
                for i in range(min(3, node_data.num_nodes())):
                    vel = node_data.velocity(i)
                    if vel is not None:
                        print(f"  Node {i}: ({vel[0]:.6e}, {vel[1]:.6e}, {vel[2]:.6e})")

            # Sample accelerations if available
            if node_data.has_accelerations:
                print("\nSample accelerations (first 3 nodes):")
                for i in range(min(3, node_data.num_nodes())):
                    acc = node_data.acceleration(i)
                    if acc is not None:
                        print(f"  Node {i}: ({acc[0]:.6e}, {acc[1]:.6e}, {acc[2]:.6e})")

            # Global variables if available
            global_vars = first_state.global_variables()
            if global_vars:
                print(f"\nGlobal variables: {len(global_vars)} values")
                print(f"  First 5: {global_vars[:5]}")

        # Summary statistics
        if len(states) > 1:
            print_separator("Summary Statistics")
            times = [state.time for state in states]
            print(f"Time range: {min(times):.6e} to {max(times):.6e} s")
            print(f"Time step: ~{(max(times) - min(times)) / (len(times) - 1):.6e} s")

            # Calculate displacement magnitudes for last state
            last_state = states[-1]
            last_node_data = last_state.node_data
            displacements = last_node_data.displacements()

            if displacements:
                magnitudes = [
                    (d[0]**2 + d[1]**2 + d[2]**2)**0.5
                    for d in displacements
                ]
                max_disp = max(magnitudes)
                avg_disp = sum(magnitudes) / len(magnitudes)

                print(f"\nDisplacement magnitude at final state:")
                print(f"  Maximum: {max_disp:.6e}")
                print(f"  Average: {avg_disp:.6e}")

        print_separator()
        print("Successfully read d3plot file!")

    except Exception as e:
        print(f"\nError: {e}")
        sys.exit(1)


if __name__ == "__main__":
    main()
