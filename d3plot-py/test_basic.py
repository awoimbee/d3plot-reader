#!/usr/bin/env python3
"""Simple test script for d3plot-py package."""

import sys

from d3plot_py import D3plot


def test_basic():
    """Test basic d3plot reading functionality."""
    # Path to test file
    d3plot_path = "../data/test_data01/surface.d3plot"

    print("=" * 70)
    print("Testing d3plot-py Python bindings")
    print("=" * 70)

    # Test 1: Open file
    print("\n[TEST 1] Opening d3plot file...")
    try:
        d3plot = D3plot.open(d3plot_path)
        print(f"✓ Successfully opened: {d3plot_path}")
    except Exception as e:
        print(f"✗ Failed to open file: {e}")
        return False

    # Test 2: Basic information
    print("\n[TEST 2] Reading basic information...")
    try:
        title = d3plot.title
        num_nodes = d3plot.num_nodes()
        num_states = d3plot.num_states()
        num_shells = d3plot.num_shells()
        num_solids = d3plot.num_solids()
        num_beams = d3plot.num_beams()

        print(f"✓ Title: {title}")
        print(f"✓ Number of nodes: {num_nodes}")
        print(f"✓ Number of shells: {num_shells}")
        print(f"✓ Number of solids: {num_solids}")
        print(f"✓ Number of beams: {num_beams}")
        print(f"✓ Number of states: {num_states}")
    except Exception as e:
        print(f"✗ Failed to read basic info: {e}")
        return False

    # Test 3: Header
    print("\n[TEST 3] Reading header...")
    try:
        header = d3plot.header
        print(f"✓ NDIM: {header.ndim}")
        print(f"✓ Has velocities: {header.has_velocities}")
        print(f"✓ Has accelerations: {header.has_accelerations}")
        print(f"✓ Has temperatures: {header.has_temperatures}")

        # Test to_dict
        header_dict = header.to_dict()
        print(f"✓ Header dictionary has {len(header_dict)} fields")
    except Exception as e:
        print(f"✗ Failed to read header: {e}")
        return False

    # Test 4: Geometry
    print("\n[TEST 4] Reading geometry...")
    try:
        geometry = d3plot.geometry
        print(f"✓ Geometry has {geometry.num_nodes()} nodes")
        print(f"✓ Geometry has {geometry.num_shells()} shells")

        # Test bounding box
        bbox = geometry.bounding_box()
        if bbox:
            (min_x, min_y, min_z), (max_x, max_y, max_z) = bbox
            print(
                f"✓ Bounding box: ({min_x:.2f}, {min_y:.2f}, {min_z:.2f}) to ({max_x:.2f}, {max_y:.2f}, {max_z:.2f})",
            )
        else:
            print("✓ No nodes (empty bounding box)")
    except Exception as e:
        print(f"✗ Failed to read geometry: {e}")
        return False

    # Test 5: Nodes
    print("\n[TEST 5] Reading nodes...")
    try:
        nodes = geometry.nodes()
        if len(nodes) > 0:
            first_node = nodes[0]
            print(f"✓ First node ID: {first_node.id}")
            print(
                f"✓ First node position: ({first_node.x:.6f}, {first_node.y:.6f}, {first_node.z:.6f})",
            )

            # Test node methods
            pos = first_node.position()
            print(f"✓ Node.position() returns: {pos}")

            if len(nodes) > 1:
                dist = first_node.distance_to(nodes[1])
                print(f"✓ Distance to second node: {dist:.6f}")
        else:
            print("✓ No nodes in geometry")
    except Exception as e:
        print(f"✗ Failed to read nodes: {e}")
        return False

    # Test 6: Elements
    print("\n[TEST 6] Reading elements...")
    try:
        shells = geometry.shells()
        if len(shells) > 0:
            first_shell = shells[0]
            print(f"✓ First shell ID: {first_shell.id}")
            print(f"✓ First shell type: {first_shell.element_type}")
            print(f"✓ First shell part ID: {first_shell.part_id}")
            print(f"✓ First shell material ID: {first_shell.material_id}")
            print(f"✓ First shell nodes: {first_shell.nodes}")
            print(f"✓ First shell num_nodes: {first_shell.num_nodes()}")
        else:
            print("✓ No shell elements")

        solids = geometry.solids()
        print(f"✓ Number of solid elements: {len(solids)}")

        beams = geometry.beams()
        print(f"✓ Number of beam elements: {len(beams)}")
    except Exception as e:
        print(f"✗ Failed to read elements: {e}")
        return False

    # Test 7: States
    print("\n[TEST 7] Reading states...")
    try:
        states = d3plot.states()
        print(f"✓ Total states: {len(states)}")

        if len(states) > 0:
            # Test first state
            first_state = states[0]
            print(f"✓ First state time: {first_state.time}")

            # Test node data
            node_data = first_state.node_data
            print(f"✓ Node data has {node_data.num_nodes()} nodes")
            print(f"✓ Has velocities: {node_data.has_velocities}")
            print(f"✓ Has accelerations: {node_data.has_accelerations}")
            print(f"✓ Has temperatures: {node_data.has_temperatures}")

            # Test displacement access
            if node_data.num_nodes() > 0:
                disp = node_data.displacement(0)
                print(
                    f"✓ First node displacement: ({disp[0]:.6e}, {disp[1]:.6e}, {disp[2]:.6e})",
                )

                # Test velocities if available
                if node_data.has_velocities:
                    vel = node_data.velocity(0)
                    if vel:
                        print(
                            f"✓ First node velocity: ({vel[0]:.6e}, {vel[1]:.6e}, {vel[2]:.6e})",
                        )

                # Test accelerations if available
                if node_data.has_accelerations:
                    acc = node_data.acceleration(0)
                    if acc:
                        print(
                            f"✓ First node acceleration: ({acc[0]:.6e}, {acc[1]:.6e}, {acc[2]:.6e})",
                        )

            # Test global variables
            global_vars = first_state.global_variables()
            if global_vars:
                print(f"✓ Global variables: {len(global_vars)} values")
            else:
                print("✓ No global variables")

            # Test last state
            if len(states) > 1:
                last_state = states[-1]
                print(f"✓ Last state time: {last_state.time}")
    except Exception as e:
        print(f"✗ Failed to read states: {e}")
        return False

    # Test 8: Bulk data access
    print("\n[TEST 8] Testing bulk data access...")
    try:
        if len(states) > 0:
            first_state = states[0]
            node_data = first_state.node_data

            # Get all displacements
            all_disps = node_data.displacements()
            print(f"✓ Retrieved {len(all_disps)} displacements")

            # Get all velocities
            if node_data.has_velocities:
                all_vels = node_data.velocities()
                if all_vels:
                    print(f"✓ Retrieved {len(all_vels)} velocities")

            # Get all accelerations
            if node_data.has_accelerations:
                all_accs = node_data.accelerations()
                if all_accs:
                    print(f"✓ Retrieved {len(all_accs)} accelerations")
    except Exception as e:
        print(f"✗ Failed bulk data access: {e}")
        return False

    # Test 9: File paths
    print("\n[TEST 9] Testing file paths...")
    try:
        file_paths = d3plot.file_paths()
        print(f"✓ Number of files used: {len(file_paths)}")
        for i, path in enumerate(file_paths):
            print(f"  File {i + 1}: {path}")
    except Exception as e:
        print(f"✗ Failed to get file paths: {e}")
        return False

    # Test 10: repr methods
    print("\n[TEST 10] Testing __repr__ methods...")
    try:
        print(f"✓ D3plot repr: {d3plot!r}")
        print(f"✓ Header repr: {header!r}")
        print(f"✓ Geometry repr: {geometry!r}")
        if len(nodes) > 0:
            print(f"✓ Node repr: {nodes[0]!r}")
        if len(shells) > 0:
            print(f"✓ Element repr: {shells[0]!r}")
        if len(states) > 0:
            print(f"✓ State repr: {states[0]!r}")
            print(f"✓ NodeData repr: {states[0].node_data!r}")
    except Exception as e:
        print(f"✗ Failed __repr__ tests: {e}")
        return False

    print("\n" + "=" * 70)
    print("✓ All tests passed!")
    print("=" * 70)
    return True


if __name__ == "__main__":
    try:
        success = test_basic()
        sys.exit(0 if success else 1)
    except Exception as e:
        print(f"\n✗ Unexpected error: {e}")
        import traceback

        traceback.print_exc()
        sys.exit(1)
