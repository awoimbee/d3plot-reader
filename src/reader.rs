//! Reader module for d3plot binary files
//!
//! This module handles the low-level reading and parsing of binary d3plot files.
//! It supports both single-precision and double-precision files, as well as
//! multiple file families (d3plot, d3plot01, d3plot02, etc.).

use crate::error::{D3plotError, Result};
use crate::geometry::{Geometry, Node, Element};
use crate::header::Header;
use crate::parser;
use crate::state::{State, NodeData, ElementData};

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

/// Word size for reading (4 bytes for single precision, 8 for double)
const WORD_SIZE_SINGLE: usize = 4;
#[allow(dead_code)]
#[allow(dead_code)]
const WORD_SIZE_DOUBLE: usize = 8;

/// Reader for d3plot files
pub struct D3plotReader {
    /// List of file paths (d3plot, d3plot01, etc.)
    file_paths: Vec<PathBuf>,
    /// Current file being read
    current_file: Option<BufReader<File>>,
    /// Current file index
    #[allow(dead_code)]
    current_file_index: usize,
    /// Word size (4 or 8 bytes)
    #[allow(dead_code)]
    word_size: usize,
    /// Endianness (true = big endian, false = little endian)
    #[allow(dead_code)]
    big_endian: bool,
    /// Current position in bytes
    position: u64,
}

impl D3plotReader {
    /// Create a new reader for a d3plot file
    /// Create a new D3plotReader for the given file
    ///
    /// This will automatically detect related family files (d3plot01, d3plot02, etc.)
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();

        // Find all family files
        let file_paths = Self::find_family_files(path)?;

        if file_paths.is_empty() {
            return Err(D3plotError::FileNotFound(path.display().to_string()));
        }

        // Open the first file
        let file = File::open(&file_paths[0])?;
        let reader = BufReader::new(file);

        Ok(D3plotReader {
            file_paths,
            current_file: Some(reader),
            current_file_index: 0,
            word_size: WORD_SIZE_SINGLE,
            big_endian: false,
            position: 0,
        })
    }

    /// Find all family files (d3plot, d3plot01, d3plot02, etc.)
    fn find_family_files(base_path: &Path) -> Result<Vec<PathBuf>> {
        let mut files = vec![base_path.to_path_buf()];

        // Try to find numbered family files
        let base_name = base_path.to_string_lossy();
        for i in 1..1000 {
            let family_path = if i < 10 {
                PathBuf::from(format!("{}0{}", base_name, i))
            } else {
                PathBuf::from(format!("{}{}", base_name, i))
            };

            if family_path.exists() {
                files.push(family_path);
            } else {
                break;
            }
        }

        Ok(files)
    }

    /// Detect file format (endianness and word size)
    /// Read a buffer of bytes from the current file
    /// Automatically switches to the next file if EOF is reached
    fn read_buffer(&mut self, size: usize) -> Result<Vec<u8>> {
        let mut buffer = vec![0u8; size];
        let mut bytes_read = 0;

        while bytes_read < size {
            let reader = self
                .current_file
                .as_mut()
                .ok_or_else(|| D3plotError::invalid_format("No file is open"))?;

            match reader.read(&mut buffer[bytes_read..]) {
                Ok(0) => {
                    // EOF reached, try to switch to next file
                    if self.current_file_index + 1 < self.file_paths.len() {
                        // Open next file
                        self.current_file_index += 1;
                        let file = File::open(&self.file_paths[self.current_file_index])?;
                        self.current_file = Some(BufReader::new(file));
                        self.position = 0;
                        // Continue reading from new file
                    } else {
                        // No more files, return EOF error
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            "Reached end of all d3plot files",
                        )
                        .into());
                    }
                }
                Ok(n) => {
                    bytes_read += n;
                    self.position += n as u64;
                }
                Err(e) => return Err(e.into()),
            }
        }

        Ok(buffer)
    }

    /// Read the header from the d3plot file
    pub fn read_header(&mut self) -> Result<Header> {
        // Calculate header size (64 words minimum for base header)
        let base_header_size = 64 * self.word_size;

        // Read the base header buffer
        let buffer = self.read_buffer(base_header_size)?;

        // Parse using nom
        let (_remaining, header) = parser::parse_header(&buffer)
            .map_err(|e| D3plotError::invalid_format(format!("Failed to parse header: {:?}", e)))?;

        // Check if we need to read extended header
        if header.extra() != 0 {
            // Read additional 16 words for extended header
            let extra_size = 16 * self.word_size;
            let _extra_buffer = self.read_buffer(extra_size)?;
            // Extended header parsing is already handled in parser::parse_header
        }

        header.validate()?;
        Ok(header)
    }

    /// Read geometry data
    pub fn read_geometry(&mut self, header: &Header) -> Result<Geometry> {
        let n_nodes = header.numnp() as usize;
        let n_solids = header.nel8().abs() as usize;
        let n_shells = header.nel4() as usize;
        let n_beams = header.nel2() as usize;
        let n_thick_shells = header.nelth() as usize;

        // Calculate the size of the geometry section
        // Node coordinates: 3 floats per node
        let node_coord_size = n_nodes * 3 * self.word_size;
        // Solids: 9 ints per element (8 nodes + 1 part_id)
        let solid_size = n_solids * 9 * self.word_size;
        // Extra nodes for 10-node tets: 2 ints per solid if nel8 < 0
        let extra_node_size = if header.nel8() < 0 { n_solids * 2 * self.word_size } else { 0 };
        // Thick shells: 9 ints per element (8 nodes + 1 part_id)
        let thick_shell_size = n_thick_shells * 9 * self.word_size;
        // Beams: 6 ints per element (5 nodes + 1 part_id)
        let beam_size = n_beams * 6 * self.word_size;
        // Shells: 5 ints per element (4 nodes + 1 part_id)
        let shell_size = n_shells * 5 * self.word_size;

        let geometry_size = node_coord_size + solid_size + extra_node_size + 
                           thick_shell_size + beam_size + shell_size;

        // Read the geometry buffer
        let buffer = self.read_buffer(geometry_size)?;

        // Parse geometry using nom
        let (_, (node_coords, node_ids, geometry_elements)) = 
            parser::parse_geometry_section(&buffer, header)
                .map_err(|e| D3plotError::invalid_format(
                    format!("Failed to parse geometry: {:?}", e)
                ))?;

        // Create geometry structure
        let mut geometry = Geometry::with_capacity(
            n_nodes,
            n_solids,
            n_shells,
            n_beams,
            n_thick_shells,
        );

        // Add nodes
        for (i, &(x, y, z)) in node_coords.iter().enumerate() {
            let node_id = if i < node_ids.len() {
                node_ids[i]
            } else {
                (i + 1) as i64 // 1-indexed fallback
            };
            geometry.add_node(Node::new(node_id, x, y, z));
        }

        // Add solid elements
        for solid in geometry_elements.solids {
            let nodes: Vec<i64> = solid.node_indices.iter().map(|&n| n as i64).collect();
            let elem = Element::new_solid(
                0, // ID will be assigned sequentially
                solid.part_id,
                solid.part_id, // Use part_id as material_id
                nodes,
            )?;
            geometry.add_solid(elem)?;
        }

        // Add thick shell elements
        for tshell in geometry_elements.thick_shells {
            let nodes: Vec<i64> = tshell.node_indices.iter().map(|&n| n as i64).collect();
            let elem = Element::new_thick_shell(
                0,
                tshell.part_id,
                tshell.part_id,
                nodes,
            )?;
            geometry.add_thick_shell(elem)?;
        }

        // Add beam elements
        for beam in geometry_elements.beams {
            let nodes: Vec<i64> = beam.node_indices.iter().map(|&n| n as i64).collect();
            let elem = Element::new_beam(
                0,
                beam.part_id,
                beam.part_id,
                nodes,
            )?;
            geometry.add_beam(elem)?;
        }

        // Add shell elements
        for shell in geometry_elements.shells {
            let nodes: Vec<i64> = shell.node_indices.iter().map(|&n| n as i64).collect();
            let elem = Element::new_shell(
                0,
                shell.part_id,
                shell.part_id,
                nodes,
            )?;
            geometry.add_shell(elem)?;
        }

        Ok(geometry)
    }
    
    /// Read a single state
    pub fn read_state(&mut self, header: &Header, _geometry: &Geometry) -> Result<State> {
        let n_nodes = header.numnp() as usize;
        let n_dimensions = 3;
        
        // Calculate state data size
        let mut state_size = self.word_size; // time
        state_size += header.nglbv() as usize * self.word_size; // global vars
        state_size += n_nodes * n_dimensions * self.word_size; // displacements
        
        if header.has_temperatures() {
            state_size += n_nodes * self.word_size;
        }
        if header.has_velocities() {
            state_size += n_nodes * n_dimensions * self.word_size;
        }
        if header.has_accelerations() {
            state_size += n_nodes * n_dimensions * self.word_size;
        }
        
        // Add element data sizes (simplified)
        let n_solids = header.nel8().abs() as usize;
        let n_shells = header.nel4() as usize;
        let n_beams = header.nel2() as usize;
        
        if n_solids > 0 && header.nv3d() > 0 {
            state_size += n_solids * header.nv3d() as usize * self.word_size;
        }
        if n_shells > 0 {
            // Simplified shell data calculation
            let nv_per_shell = 6 * header.neiph().max(1) as usize;
            state_size += n_shells * nv_per_shell * self.word_size;
        }
        if n_beams > 0 {
            state_size += n_beams * 6 * self.word_size; // Simplified
        }
        
        // Read the state buffer
        let buffer = self.read_buffer(state_size)?;
        
        // Parse state using nom
        let (_, state_data) = parser::parse_state(&buffer, header)
            .map_err(|e| D3plotError::invalid_format(
                format!("Failed to parse state: {:?}", e)
            ))?;
        
        // Create NodeData from parsed data
        let mut node_data = NodeData::new(state_data.node_displacements);
        node_data.velocities = state_data.node_velocities;
        node_data.accelerations = state_data.node_accelerations;
        node_data.temperatures = state_data.node_temperatures;
        
        let mut state = State::new(state_data.time, node_data);
        state.global_data = state_data.global_vars;
        
        // Add element data
        if !state_data.solid_data.is_empty() {
            state.solid_data = Some(ElementData::new("solid".to_string(), state_data.solid_data));
        }
        if !state_data.shell_data.is_empty() {
            state.shell_data = Some(ElementData::new("shell".to_string(), state_data.shell_data));
        }
        if !state_data.beam_data.is_empty() {
            state.beam_data = Some(ElementData::new("beam".to_string(), state_data.beam_data));
        }
        
        Ok(state)
    }

    /// Read all states from the file
    pub fn read_all_states(
        &mut self,
        header: &Header,
        geometry: &Geometry,
    ) -> Result<Vec<State>> {
        let mut states = Vec::new();
        
        // Try to read states until we hit EOF on all files
        loop {
            match self.read_state(header, geometry) {
                Ok(state) => {
                    states.push(state);
                }
                Err(D3plotError::Io(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    // End of all files reached
                    break;
                }
                Err(e) => {
                    // For other errors, if we've read at least some states, return what we have
                    if states.is_empty() {
                        return Err(e);
                    } else {
                        eprintln!("Warning: Error reading state (returning {} states read so far): {}", states.len(), e);
                        break;
                    }
                }
            }
        }
        
        Ok(states)
    }

    /// Get the list of file paths
    pub fn get_file_paths(&self) -> Vec<PathBuf> {
        self.file_paths.clone()
    }
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reader_word_sizes() {
        assert_eq!(WORD_SIZE_SINGLE, 4);
        assert_eq!(WORD_SIZE_DOUBLE, 8);
    }
}
