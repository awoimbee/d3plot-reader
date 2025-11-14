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
    fn test_parse_node_ids() {
        let mut data = Vec::new();
        data.extend_from_slice(&1i32.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        data.extend_from_slice(&3i32.to_le_bytes());

        let (remaining, ids) = parse_node_ids(&data, 3, false).unwrap();
        assert_eq!(ids, vec![1, 2, 3]);
        assert_eq!(remaining.len(), 0);
    }
}
