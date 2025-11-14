#!/usr/bin/env python3
"""NumPy integration example for d3plot-py library.

This script demonstrates how to convert d3plot data to NumPy arrays
for efficient numerical analysis and visualization.
"""

import sys

import numpy as np

from d3plot_py import D3plot


def main():
    if len(sys.argv) < 2:
        print("Usage: python numpy_example.py <path_to_d3plot>")
        print("\nExample: python numpy_example.py ../data/d3plot")
        sys.exit(1)

    d3plot_path = sys.argv[1]

    print(f"Opening d3plot file: {d3plot_path}\n")

    try:
        # Open the d3plot file
        d3plot = D3plot.open(d3plot_path)

        print("=" * 70)
        print("  Converting d3plot data to NumPy arrays")
        print("=" * 70)

        # Get geometry
        geometry = d3plot.geometry

        # Convert nodes to NumPy array
        print("\n1. Node Coordinates")
        print("-" * 70)
        nodes = geometry.nodes()
        node_coords = np.array([(n.x, n.y, n.z) for n in nodes])
        node_ids = np.array([n.id for n in nodes])

        print(f"Node coordinates shape: {node_coords.shape}")
        print(f"Node IDs shape: {node_ids.shape}")
        print("\nFirst 5 nodes:")
        for i in range(min(5, len(nodes))):
            print(
                f"  ID {node_ids[i]:8d}: ({node_coords[i, 0]:10.4f}, "
                f"{node_coords[i, 1]:10.4f}, {node_coords[i, 2]:10.4f})",
            )

        # Calculate center of mass
        center_of_mass = np.mean(node_coords, axis=0)
        print(
            f"\nCenter of mass: ({center_of_mass[0]:.4f}, "
            f"{center_of_mass[1]:.4f}, {center_of_mass[2]:.4f})",
        )

        # Calculate bounding box using NumPy
        bbox_min = np.min(node_coords, axis=0)
        bbox_max = np.max(node_coords, axis=0)
        bbox_size = bbox_max - bbox_min

        print("\nBounding box (NumPy calculated):")
        print(f"  Min: ({bbox_min[0]:.4f}, {bbox_min[1]:.4f}, {bbox_min[2]:.4f})")
        print(f"  Max: ({bbox_max[0]:.4f}, {bbox_max[1]:.4f}, {bbox_max[2]:.4f})")
        print(f"  Size: ({bbox_size[0]:.4f}, {bbox_size[1]:.4f}, {bbox_size[2]:.4f})")

        # Convert elements to NumPy arrays
        if geometry.num_shells() > 0:
            print("\n2. Shell Element Connectivity")
            print("-" * 70)
            shells = geometry.shells()
            shell_ids = np.array([s.id for s in shells])
            shell_connectivity = np.array([s.nodes for s in shells])
            shell_parts = np.array([s.part_id for s in shells])

            print(f"Shell IDs shape: {shell_ids.shape}")
            print(f"Shell connectivity shape: {shell_connectivity.shape}")
            print(f"Shell parts shape: {shell_parts.shape}")
            print("\nFirst 3 shells:")
            for i in range(min(3, len(shells))):
                print(
                    f"  Shell {shell_ids[i]:8d}: nodes={shell_connectivity[i]}, "
                    f"part={shell_parts[i]}",
                )

            # Find unique parts
            unique_parts = np.unique(shell_parts)
            print(f"\nUnique parts: {unique_parts}")
            print(f"Number of parts: {len(unique_parts)}")

            # Count shells per part
            print("\nShells per part:")
            for part_id in unique_parts[:10]:  # Show first 10
                count = np.sum(shell_parts == part_id)
                print(f"  Part {part_id:5d}: {count:8d} shells")

        if geometry.num_solids() > 0:
            print("\n3. Solid Element Connectivity")
            print("-" * 70)
            solids = geometry.solids()
            solid_ids = np.array([s.id for s in solids])
            solid_connectivity = np.array([s.nodes for s in solids])
            solid_parts = np.array([s.part_id for s in solids])

            print(f"Solid IDs shape: {solid_ids.shape}")
            print(f"Solid connectivity shape: {solid_connectivity.shape}")
            print(f"Solid parts shape: {solid_parts.shape}")
            print("\nFirst 3 solids:")
            for i in range(min(3, len(solids))):
                print(
                    f"  Solid {solid_ids[i]:8d}: nodes={solid_connectivity[i]}, "
                    f"part={solid_parts[i]}",
                )

        # Process state data
        states = d3plot.states()
        if states:
            print("\n4. State Data (Time History)")
            print("-" * 70)

            # Extract time values
            times = np.array([state.time for state in states])
            print(f"Number of time steps: {len(times)}")
            print(f"Time array shape: {times.shape}")
            print(f"Time range: {times[0]:.6e} to {times[-1]:.6e} s")

            if len(times) > 1:
                dt = np.diff(times)
                print(f"Time step (avg): {np.mean(dt):.6e} s")
                print(f"Time step (min): {np.min(dt):.6e} s")
                print(f"Time step (max): {np.max(dt):.6e} s")

            # Convert all displacements to 3D NumPy array
            print("\n5. Displacement Field")
            print("-" * 70)

            all_displacements = []
            for state in states:
                disps = state.node_data.displacements()
                all_displacements.append(np.array(disps))

            # Shape: (time_steps, nodes, 3)
            displacement_array = np.stack(all_displacements)
            print(f"Displacement array shape: {displacement_array.shape}")
            print(
                f"  Dimensions: (time_steps={displacement_array.shape[0]}, "
                f"nodes={displacement_array.shape[1]}, xyz={displacement_array.shape[2]})",
            )

            # Calculate displacement magnitudes
            disp_magnitudes = np.linalg.norm(displacement_array, axis=2)
            print(f"\nDisplacement magnitude shape: {disp_magnitudes.shape}")

            # Statistics for each time step
            max_disps = np.max(disp_magnitudes, axis=1)
            mean_disps = np.mean(disp_magnitudes, axis=1)

            print("\nDisplacement statistics by time step:")
            print(f"{'Time':>12s}  {'Max Disp':>12s}  {'Mean Disp':>12s}")
            for i in range(min(10, len(states))):
                print(f"{times[i]:12.6e}  {max_disps[i]:12.6e}  {mean_disps[i]:12.6e}")
            if len(states) > 10:
                print(f"  ... and {len(states) - 10} more time steps")

            # Find node with maximum displacement at final time
            final_disp_mags = disp_magnitudes[-1]
            max_disp_node_idx = np.argmax(final_disp_mags)
            max_disp_value = final_disp_mags[max_disp_node_idx]
            max_disp_coords = node_coords[max_disp_node_idx]

            print("\nNode with maximum displacement at final time:")
            print(f"  Node index: {max_disp_node_idx}")
            print(f"  Node ID: {node_ids[max_disp_node_idx]}")
            print(
                f"  Position: ({max_disp_coords[0]:.4f}, "
                f"{max_disp_coords[1]:.4f}, {max_disp_coords[2]:.4f})",
            )
            print(f"  Displacement magnitude: {max_disp_value:.6e}")
            print(f"  Displacement vector: {displacement_array[-1, max_disp_node_idx]}")

            # Velocity field if available
            first_state = states[0]
            if first_state.node_data.has_velocities:
                print("\n6. Velocity Field")
                print("-" * 70)

                all_velocities = []
                for state in states:
                    vels = state.node_data.velocities()
                    if vels is not None:
                        all_velocities.append(np.array(vels))

                if all_velocities:
                    velocity_array = np.stack(all_velocities)
                    print(f"Velocity array shape: {velocity_array.shape}")

                    vel_magnitudes = np.linalg.norm(velocity_array, axis=2)
                    max_vels = np.max(vel_magnitudes, axis=1)

                    print("\nMaximum velocity over time:")
                    for i in range(min(5, len(states))):
                        print(f"  Time {times[i]:12.6e}: {max_vels[i]:12.6e} m/s")

            # Acceleration field if available
            if first_state.node_data.has_accelerations:
                print("\n7. Acceleration Field")
                print("-" * 70)

                all_accelerations = []
                for state in states:
                    accs = state.node_data.accelerations()
                    if accs is not None:
                        all_accelerations.append(np.array(accs))

                if all_accelerations:
                    acceleration_array = np.stack(all_accelerations)
                    print(f"Acceleration array shape: {acceleration_array.shape}")

                    acc_magnitudes = np.linalg.norm(acceleration_array, axis=2)
                    max_accs = np.max(acc_magnitudes, axis=1)

                    print("\nMaximum acceleration over time:")
                    for i in range(min(5, len(states))):
                        print(f"  Time {times[i]:12.6e}: {max_accs[i]:12.6e} m/s²")

            # Calculate kinetic energy evolution (simplified)
            print("\n8. Derived Quantities")
            print("-" * 70)

            # Calculate deformed positions at final time
            final_positions = node_coords + displacement_array[-1]

            # Calculate center of mass displacement
            com_displacement = np.mean(displacement_array[-1], axis=0)
            print("Center of mass displacement at final time:")
            print(
                f"  ({com_displacement[0]:.6e}, {com_displacement[1]:.6e}, "
                f"{com_displacement[2]:.6e})",
            )

            # Calculate principal displacement directions at final time
            from numpy.linalg import svd

            U, S, Vt = svd(displacement_array[-1], full_matrices=False)
            print("\nPrincipal displacement directions (SVD):")
            print(f"  Singular values: {S[:3]}")
            print(f"  Direction 1: {Vt[0]}")
            print(f"  Direction 2: {Vt[1]}")
            print(f"  Direction 3: {Vt[2]}")

        print("\n" + "=" * 70)
        print("  Data conversion complete!")
        print("=" * 70)
        print("\nSuggested next steps:")
        print("  - Use matplotlib for visualization")
        print("  - Export to VTK for 3D visualization")
        print("  - Perform statistical analysis")
        print("  - Calculate strain/stress fields")

    except Exception as e:
        print(f"\nError: {e}")
        import traceback

        traceback.print_exc()
        sys.exit(1)


if __name__ == "__main__":
    main()
