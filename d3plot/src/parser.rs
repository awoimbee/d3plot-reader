//! Parser module using nom for parsing d3plot binary files
//!
//! This module provides parsing functions for the d3plot binary format
//! using the nom parser combinator library.

use crate::error::{D3plotError, Result};
use crate::header::Header;
use nom::number::complete::{le_f32, le_i32, le_i64};
use nom::IResult;
use nom::{bytes::complete::take, multi::count};

/// Determines the byte order and word size from the file header
pub fn detect_format(input: &[u8]) -> Result<(bool, usize)> {
    if input.len() < 4 {
        return Err(D3plotError::invalid_format(
            "File too small to detect format",
        ));
    }

    // Read the first word to check endianness
    let value_le = i32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    let value_be = i32::from_be_bytes([input[0], input[1], input[2], input[3]]);

    // Simple heuristic: the correct endianness should give a reasonable value
    // for the first part of the title or a small integer
    let big_endian = if value_le.abs() < 1000000 && value_be.abs() >= 1000000 {
        false
    } else if value_be.abs() < 1000000 && value_le.abs() >= 1000000 {
        true
    } else {
        // Default to little endian
        false
    };

    // For now, assume single precision (can be enhanced to detect double)
    let word_size = 4;

    Ok((big_endian, word_size))
}

/// Parse a title (10 words = 40 bytes for single precision)
fn parse_title(input: &[u8]) -> IResult<&[u8], String> {
    let (input, title_bytes) = take(40usize)(input)?;
    let title = String::from_utf8_lossy(title_bytes).trim().to_string();
    Ok((input, title))
}

/// Parse the main header of a d3plot file
pub fn parse_header(input: &[u8]) -> IResult<&[u8], Header> {
    let mut header = Header::new();

    // Word 0-9: Title (40 bytes)
    let (input, title) = parse_title(input)?;
    header.set_title(title);

    // Word 10: runtime (integer timestamp)
    let (input, runtime) = le_i32(input)?;
    header.set_runtime(runtime as f32);

    // Word 11: filetype
    let (input, filetype) = le_i32(input)?;
    header.set_file_type(filetype);

    // Word 12: source_version
    let (input, source_version) = le_i32(input)?;
    header.set_source_version(source_version);

    // Word 13: release_version (stored as 4 bytes, but treated as string data)
    let (input, _release_version) = le_i32(input)?;

    // Word 14: version
    let (input, version) = le_f32(input)?;
    header.set_version(version);

    // Word 15: NDIM (number of dimensions)
    let (input, ndim) = le_i32(input)?;
    eprintln!("DEBUG: NDIM = {}", ndim);
    header.set_ndim(ndim);

    // Word 16: NUMNP (number of nodes)
    let (input, numnp) = le_i32(input)?;
    eprintln!("DEBUG: NUMNP = {}", numnp);
    header.set_numnp(numnp);

    // Word 17: ICODE (rigid road surface)
    let (input, icode) = le_i32(input)?;
    header.set_icode(icode);

    // Word 18: NGLBV (number of global variables)
    let (input, nglbv) = le_i32(input)?;
    header.set_nglbv(nglbv);

    // Word 19: IT (temperature flag)
    let (input, it) = le_i32(input)?;
    header.set_it(it);

    // Word 20: IU (velocity flag)
    let (input, iu) = le_i32(input)?;
    header.set_iu(iu);

    // Word 21: IV (acceleration flag)
    let (input, iv) = le_i32(input)?;
    header.set_iv(iv);

    // Word 22: IA (not used)
    let (input, _ia) = le_i32(input)?;

    // Word 23: NEL8 (8-node solids)
    let (input, nel8) = le_i32(input)?;
    eprintln!("DEBUG: NEL8 = {}", nel8);
    header.set_nel8(nel8);

    // Word 24: NUMMAT8 (number of solid materials)
    let (input, _nummat8) = le_i32(input)?;

    // Word 25: NUMDS (thick shells, also known as NELTH)
    let (input, nelth) = le_i32(input)?;
    eprintln!("DEBUG: NELTH = {}", nelth);
    header.set_nelth(nelth);

    // Word 26: NUMST (unused)
    let (input, _numst) = le_i32(input)?;

    // Word 27: NV3D (solid element variables)
    let (input, nv3d) = le_i32(input)?;
    header.set_nv3d(nv3d);

    // Word 28: NEL2 (beams)
    let (input, nel2) = le_i32(input)?;
    eprintln!("DEBUG: NEL2 = {}", nel2);
    header.set_nel2(nel2);

    // Word 29: NUMMAT2 (number of beam materials)
    let (input, _nummat2) = le_i32(input)?;

    // Word 30: NV1D (beam variables)
    let (input, _nv1d) = le_i32(input)?;

    // Word 31: NEL4 (shells)
    let (input, nel4) = le_i32(input)?;
    eprintln!("DEBUG: NEL4 = {}", nel4);
    header.set_nel4(nel4);

    // Word 32: NUMMAT4 (number of shell materials)
    let (input, _nummat4) = le_i32(input)?;

    // Word 33: NV2D (shell variables)
    let (input, _nv2d) = le_i32(input)?;

    // Word 34: NEIPH (solid history variables)
    let (input, neiph) = le_i32(input)?;
    header.set_neiph(neiph);

    // Word 35: NEIPS (shell integration points / history vars)
    let (input, _neips) = le_i32(input)?;

    // Word 36: MAXINT (max integration points)
    let (input, _maxint) = le_i32(input)?;

    // Word 37: NMSPH (SPH nodes)
    let (input, _nmsph) = le_i32(input)?;

    // Word 38: NGPSPH (SPH materials)
    let (input, _ngpsph) = le_i32(input)?;

    // Word 39: NARBS (numbering section words)
    let (input, _narbs) = le_i32(input)?;

    // Word 40: NELT (thick shells - alternative)
    let (input, _nelt) = le_i32(input)?;

    // Word 41: NUMMATT (thick shell materials)
    let (input, _nummatt) = le_i32(input)?;

    // Word 42: NV3DT (thick shell variables)
    let (input, _nv3dt) = le_i32(input)?;

    // Word 43: IOSHL1
    let (input, ioshl1) = le_i32(input)?;
    header.set_ioshl1(ioshl1);

    // Word 44: IOSHL2
    let (input, ioshl2) = le_i32(input)?;
    header.set_ioshl2(ioshl2);

    // Word 45: IOSHL3
    let (input, ioshl3) = le_i32(input)?;
    header.set_ioshl3(ioshl3);

    // Word 46: IOSHL4
    let (input, ioshl4) = le_i32(input)?;
    header.set_ioshl4(ioshl4);

    // Word 47: IALEMAT
    let (input, _ialemat) = le_i32(input)?;

    // Word 48: NCFDV1
    let (input, _ncfdv1) = le_i32(input)?;

    // Word 49: NCFDV2
    let (input, _ncfdv2) = le_i32(input)?;

    // Word 50: NADAPT
    let (input, _nadapt) = le_i32(input)?;

    // Word 51: NMMAT (number of parts)
    let (input, _nmmat) = le_i32(input)?;

    // Word 52: NUMFLUID
    let (input, _numfluid) = le_i32(input)?;

    // Word 53: INN
    let (input, _inn) = le_i32(input)?;

    // Word 54: NPEFG
    let (input, _npefg) = le_i32(input)?;

    // Word 55: NEL48 (8-node shells)
    let (input, _nel48) = le_i32(input)?;

    // Word 56: IDTDT (element deletion flag)
    let (input, idtdt) = le_i32(input)?;
    header.set_idtdt(idtdt);

    // Word 57: EXTRA
    let (input, extra) = le_i32(input)?;
    header.set_extra(extra);

    // Words 58-63: Reserved
    let (input, _) = count(le_i32, 6)(input)?;

    // If EXTRA != 0, extended header words may be present (words 64-79)
    // But we don't require them to be in the buffer - they can be read separately
    // Just return what we have parsed so far

    Ok((input, header))
}

/// Parse a complete geometry section
pub fn parse_geometry_section<'a>(
    input: &'a [u8],
    header: &'a Header,
) -> IResult<&'a [u8], (Vec<(f32, f32, f32)>, Vec<i64>, GeometryElements)> {
    let n_nodes = header.numnp() as usize;
    let n_solids = header.nel8().unsigned_abs() as usize;
    let n_thick_shells = header.nelth() as usize;
    let n_beams = header.nel2() as usize;
    let n_shells = header.nel4() as usize;
    let has_extra_nodes = header.nel8() < 0;

    // Parse node coordinates (X, Y, Z for each node)
    let (input, node_coords) = parse_node_coordinates(input, n_nodes)?;

    // Parse solid elements (8 nodes + 1 part_id = 9 integers per element)
    let (input, solid_elements) = if n_solids > 0 {
        parse_solid_elements(input, n_solids)?
    } else {
        (input, Vec::new())
    };

    // Parse extra nodes for 10-node tetrahedrons if present
    let (input, _extra_nodes) = if has_extra_nodes {
        count(count(le_i32, 2), n_solids)(input)?
    } else {
        (input, Vec::new())
    };

    // Parse thick shell elements (8 nodes + 1 part_id = 9 integers per element)
    let (input, thick_shell_elements) = if n_thick_shells > 0 {
        parse_thick_shell_elements(input, n_thick_shells)?
    } else {
        (input, Vec::new())
    };

    // Parse beam elements (5 nodes (2 main + 3 orientation) + 1 part_id = 6 integers per element)
    let (input, beam_elements) = if n_beams > 0 {
        parse_beam_elements(input, n_beams)?
    } else {
        (input, Vec::new())
    };

    // Parse shell elements (4 nodes + 1 part_id = 5 integers per element)
    let (input, shell_elements) = if n_shells > 0 {
        parse_shell_elements(input, n_shells)?
    } else {
        (input, Vec::new())
    };

    // Parse user IDs if present
    let (input, node_ids) = if header.narbs() != 0 {
        parse_user_ids(input, header)?
    } else {
        // Generate sequential IDs (1-indexed as in Fortran)
        let ids = (1..=n_nodes as i64).collect();
        (input, ids)
    };

    let geometry_elements = GeometryElements {
        solids: solid_elements,
        thick_shells: thick_shell_elements,
        beams: beam_elements,
        shells: shell_elements,
    };

    Ok((input, (node_coords, node_ids, geometry_elements)))
}

/// Geometry elements structure
#[derive(Debug, Clone)]
pub struct GeometryElements {
    pub solids: Vec<SolidElement>,
    pub thick_shells: Vec<ThickShellElement>,
    pub beams: Vec<BeamElement>,
    pub shells: Vec<ShellElement>,
}

/// Solid element data
#[derive(Debug, Clone)]
pub struct SolidElement {
    pub node_indices: [i32; 8],
    pub part_id: i32,
}

/// Thick shell element data
#[derive(Debug, Clone)]
pub struct ThickShellElement {
    pub node_indices: [i32; 8],
    pub part_id: i32,
}

/// Beam element data
#[derive(Debug, Clone)]
pub struct BeamElement {
    pub node_indices: Vec<i32>, // 2-5 nodes
    pub part_id: i32,
}

/// Shell element data
#[derive(Debug, Clone)]
pub struct ShellElement {
    pub node_indices: [i32; 4],
    pub part_id: i32,
}

/// Parse solid elements
fn parse_solid_elements(input: &[u8], n_elements: usize) -> IResult<&[u8], Vec<SolidElement>> {
    count(
        |i| {
            let (i, nodes) = count(le_i32, 8)(i)?;
            let (i, part_id) = le_i32(i)?;
            Ok((
                i,
                SolidElement {
                    node_indices: [
                        nodes[0], nodes[1], nodes[2], nodes[3], nodes[4], nodes[5], nodes[6],
                        nodes[7],
                    ],
                    part_id,
                },
            ))
        },
        n_elements,
    )(input)
}

/// Parse thick shell elements
fn parse_thick_shell_elements(
    input: &[u8],
    n_elements: usize,
) -> IResult<&[u8], Vec<ThickShellElement>> {
    count(
        |i| {
            let (i, nodes) = count(le_i32, 8)(i)?;
            let (i, part_id) = le_i32(i)?;
            Ok((
                i,
                ThickShellElement {
                    node_indices: [
                        nodes[0], nodes[1], nodes[2], nodes[3], nodes[4], nodes[5], nodes[6],
                        nodes[7],
                    ],
                    part_id,
                },
            ))
        },
        n_elements,
    )(input)
}

/// Parse beam elements
fn parse_beam_elements(input: &[u8], n_elements: usize) -> IResult<&[u8], Vec<BeamElement>> {
    count(
        |i| {
            let (i, nodes) = count(le_i32, 5)(i)?;
            let (i, part_id) = le_i32(i)?;
            // Filter out zero orientation nodes
            let mut node_indices: Vec<i32> = nodes[..2].to_vec();
            node_indices.extend(nodes[2..].iter().filter(|&&n| n != 0).copied());
            Ok((
                i,
                BeamElement {
                    node_indices,
                    part_id,
                },
            ))
        },
        n_elements,
    )(input)
}

/// Parse shell elements
fn parse_shell_elements(input: &[u8], n_elements: usize) -> IResult<&[u8], Vec<ShellElement>> {
    count(
        |i| {
            let (i, nodes) = count(le_i32, 4)(i)?;
            let (i, part_id) = le_i32(i)?;
            Ok((
                i,
                ShellElement {
                    node_indices: [nodes[0], nodes[1], nodes[2], nodes[3]],
                    part_id,
                },
            ))
        },
        n_elements,
    )(input)
}

/// Parse user IDs section
fn parse_user_ids<'a>(input: &'a [u8], header: &'a Header) -> IResult<&'a [u8], Vec<i64>> {
    // This is a simplified version - the full implementation would parse
    // the complete numbering section with NSORT, NSRH, etc.
    let n_nodes = header.numnp() as usize;

    // Skip numbering header (10 words)
    let (input, _) = count(le_i32, 10)(input)?;

    // Read node IDs
    let (input, node_ids) = count(le_i32, n_nodes)(input)?;
    let node_ids_i64 = node_ids.into_iter().map(|id| id as i64).collect();

    Ok((input, node_ids_i64))
}

/// Parse a complete state
pub fn parse_state<'a>(input: &'a [u8], header: &'a Header) -> IResult<&'a [u8], StateData> {
    let n_nodes = header.numnp() as usize;
    let _n_dimensions = 3; // Always 3D coordinates

    // Time value
    let (input, time) = le_f32(input)?;

    // Global variables
    let n_global_vars = header.nglbv() as usize;
    let (input, global_vars) = if n_global_vars > 0 {
        count(le_f32, n_global_vars)(input)?
    } else {
        (input, Vec::new())
    };

    // Node displacements (always present)
    let (input, node_displacements) = count(
        |i| {
            let (i, x) = le_f32(i)?;
            let (i, y) = le_f32(i)?;
            let (i, z) = le_f32(i)?;
            Ok((i, [x, y, z]))
        },
        n_nodes,
    )(input)?;

    // Node temperatures (if present)
    let (input, node_temperatures) = if header.has_temperatures() {
        let (i, temps) = count(le_f32, n_nodes)(input)?;
        (i, Some(temps))
    } else {
        (input, None)
    };

    // Node velocities (if present)
    let (input, node_velocities) = if header.has_velocities() {
        let (i, vels) = count(
            |j| {
                let (j, vx) = le_f32(j)?;
                let (j, vy) = le_f32(j)?;
                let (j, vz) = le_f32(j)?;
                Ok((j, [vx, vy, vz]))
            },
            n_nodes,
        )(input)?;
        (i, Some(vels))
    } else {
        (input, None)
    };

    // Node accelerations (if present)
    let (input, node_accelerations) = if header.has_accelerations() {
        let (i, accs) = count(
            |j| {
                let (j, ax) = le_f32(j)?;
                let (j, ay) = le_f32(j)?;
                let (j, az) = le_f32(j)?;
                Ok((j, [ax, ay, az]))
            },
            n_nodes,
        )(input)?;
        (i, Some(accs))
    } else {
        (input, None)
    };

    // Element data - simplified, would need full implementation for all element types
    let (input, solid_data) = parse_solid_state_data(input, header)?;
    let (input, shell_data) = parse_shell_state_data(input, header)?;
    let (input, beam_data) = parse_beam_state_data(input, header)?;

    Ok((
        input,
        StateData {
            time,
            global_vars,
            node_displacements,
            node_temperatures,
            node_velocities,
            node_accelerations,
            solid_data,
            shell_data,
            beam_data,
        },
    ))
}

/// State data structure
#[derive(Debug, Clone)]
pub struct StateData {
    pub time: f32,
    pub global_vars: Vec<f32>,
    pub node_displacements: Vec<[f32; 3]>,
    pub node_temperatures: Option<Vec<f32>>,
    pub node_velocities: Option<Vec<[f32; 3]>>,
    pub node_accelerations: Option<Vec<[f32; 3]>>,
    pub solid_data: Vec<Vec<f32>>,
    pub shell_data: Vec<Vec<f32>>,
    pub beam_data: Vec<Vec<f32>>,
}

/// Parse solid element state data
fn parse_solid_state_data<'a>(
    input: &'a [u8],
    header: &'a Header,
) -> IResult<&'a [u8], Vec<Vec<f32>>> {
    let n_solids = header.nel8().unsigned_abs() as usize;
    let n_vars = header.nv3d() as usize;

    if n_solids == 0 || n_vars == 0 {
        return Ok((input, Vec::new()));
    }

    let result = count(
        move |i| {
            let (i, vars) = count(le_f32, n_vars)(i)?;
            Ok((i, vars))
        },
        n_solids,
    )(input)?;

    Ok(result)
}

/// Parse shell element state data
fn parse_shell_state_data<'a>(
    input: &'a [u8],
    header: &'a Header,
) -> IResult<&'a [u8], Vec<Vec<f32>>> {
    let n_shells = header.nel4() as usize;

    if n_shells == 0 {
        return Ok((input, Vec::new()));
    }

    // Shell data is complex with integration points
    // This is a simplified version - full implementation would handle:
    // - Multiple integration points (NEIPH)
    // - History variables (NEIPS)
    // - Stress/strain data based on IOSHL flags

    let nv2d = 6; // Simplified: 6 stress components per shell
    let n_integration_points = header.neiph().max(1) as usize;
    let vars_per_shell = nv2d * n_integration_points;

    let result = count(
        move |i| {
            let (i, vars) = count(le_f32, vars_per_shell)(i)?;
            Ok((i, vars))
        },
        n_shells,
    )(input)?;

    Ok(result)
}

/// Parse beam element state data
fn parse_beam_state_data<'a>(
    input: &'a [u8],
    header: &'a Header,
) -> IResult<&'a [u8], Vec<Vec<f32>>> {
    let n_beams = header.nel2() as usize;

    if n_beams == 0 {
        return Ok((input, Vec::new()));
    }

    // Beam variables - simplified
    let nv1d = 6; // Typical: axial force, shear forces, moments

    let result = count(
        move |i| {
            let (i, vars) = count(le_f32, nv1d)(i)?;
            Ok((i, vars))
        },
        n_beams,
    )(input)?;

    Ok(result)
}

/// Parse node coordinates (after geometry section header)
pub fn parse_node_coordinates(
    input: &[u8],
    num_nodes: usize,
) -> IResult<&[u8], Vec<(f32, f32, f32)>> {
    count(
        |i| {
            let (i, x) = le_f32(i)?;
            let (i, y) = le_f32(i)?;
            let (i, z) = le_f32(i)?;
            Ok((i, (x, y, z)))
        },
        num_nodes,
    )(input)
}

/// Parse node IDs
pub fn parse_node_ids(input: &[u8], num_nodes: usize, use_64bit: bool) -> IResult<&[u8], Vec<i64>> {
    if use_64bit {
        count(le_i64, num_nodes)(input)
    } else {
        let (input, ids) = count(le_i32, num_nodes)(input)?;
        let ids_64 = ids.into_iter().map(|id| id as i64).collect();
        Ok((input, ids_64))
    }
}

/// Parse element connectivity (8 nodes)
pub fn parse_element_connectivity_8(
    input: &[u8],
    num_elements: usize,
    use_64bit: bool,
) -> IResult<&[u8], Vec<Vec<i64>>> {
    count(
        |i| {
            if use_64bit {
                count(le_i64, 8)(i)
            } else {
                let (i, nodes) = count(le_i32, 8)(i)?;
                let nodes_64 = nodes.into_iter().map(|n| n as i64).collect();
                Ok((i, nodes_64))
            }
        },
        num_elements,
    )(input)
}

/// Parse element connectivity (4 nodes)
pub fn parse_element_connectivity_4(
    input: &[u8],
    num_elements: usize,
    use_64bit: bool,
) -> IResult<&[u8], Vec<Vec<i64>>> {
    count(
        |i| {
            if use_64bit {
                count(le_i64, 4)(i)
            } else {
                let (i, nodes) = count(le_i32, 4)(i)?;
                let nodes_64 = nodes.into_iter().map(|n| n as i64).collect();
                Ok((i, nodes_64))
            }
        },
        num_elements,
    )(input)
}

/// Parse element connectivity (2 nodes)
pub fn parse_element_connectivity_2(
    input: &[u8],
    num_elements: usize,
    use_64bit: bool,
) -> IResult<&[u8], Vec<Vec<i64>>> {
    count(
        |i| {
            if use_64bit {
                count(le_i64, 2)(i)
            } else {
                let (i, nodes) = count(le_i32, 2)(i)?;
                let nodes_64 = nodes.into_iter().map(|n| n as i64).collect();
                Ok((i, nodes_64))
            }
        },
        num_elements,
    )(input)
}

/// Parse a vector of f32 values
pub fn parse_f32_vec(input: &[u8], count_val: usize) -> IResult<&[u8], Vec<f32>> {
    count(le_f32, count_val)(input)
}

/// Parse a vector of i32 values
pub fn parse_i32_vec(input: &[u8], count_val: usize) -> IResult<&[u8], Vec<i32>> {
    count(le_i32, count_val)(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_title() {
        let data = b"Test Title                              more data";
        let (remaining, title) = parse_title(data).unwrap();
        assert_eq!(title, "Test Title");
        assert_eq!(remaining, b"more data");
    }

    #[test]
    fn test_parse_node_coordinates() {
        let mut data = Vec::new();
        // Add two nodes
        data.extend_from_slice(&1.0f32.to_le_bytes());
        data.extend_from_slice(&2.0f32.to_le_bytes());
        data.extend_from_slice(&3.0f32.to_le_bytes());
        data.extend_from_slice(&4.0f32.to_le_bytes());
        data.extend_from_slice(&5.0f32.to_le_bytes());
        data.extend_from_slice(&6.0f32.to_le_bytes());

        let (remaining, coords) = parse_node_coordinates(&data, 2).unwrap();
        assert_eq!(coords.len(), 2);
        assert_eq!(coords[0], (1.0, 2.0, 3.0));
        assert_eq!(coords[1], (4.0, 5.0, 6.0));
        assert_eq!(remaining.len(), 0);
    }

    #[test]
    fn test_parse_node_ids_simple() {
        let mut data = Vec::new();
        data.extend_from_slice(&1i32.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        data.extend_from_slice(&3i32.to_le_bytes());

        let (remaining, ids) = parse_node_ids(&data, 3, false).unwrap();
        assert_eq!(ids, vec![1, 2, 3]);
        assert_eq!(remaining.len(), 0);
    }

    #[test]
    fn test_parse_shell_elements() {
        let mut data = Vec::new();
        // Shell 1: nodes 1,2,3,4, part 1
        for node in 1i32..=4i32 {
            data.extend_from_slice(&node.to_le_bytes());
        }
        data.extend_from_slice(&1i32.to_le_bytes());

        let (remaining, shells) = parse_shell_elements(&data, 1).unwrap();
        assert_eq!(shells.len(), 1);
        assert_eq!(shells[0].node_indices, [1, 2, 3, 4]);
        assert_eq!(shells[0].part_id, 1);
        assert_eq!(remaining.len(), 0);
    }
}
