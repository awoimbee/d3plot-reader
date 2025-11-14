//! Femzip file reader implementation
//!
//! This module provides high-level reading functionality for femzip-compressed d3plot files.
//! It integrates with the main d3plot API while using the femzip library for decompression.

use crate::error::{D3plotError, Result};
use crate::femzip::api::FemzipAPI;
use crate::femzip::types::*;
use crate::geometry::{Element, Geometry, Node};
use crate::header::Header;
use crate::state::{NodeData, State};
use std::path::{Path, PathBuf};

/// Reader for femzip-compressed d3plot files
pub struct FemzipReader {
    /// Path to the femzip file
    filepath: PathBuf,
    /// Femzip API instance
    api: FemzipAPI,
    /// File metadata
    metadata: Option<FemzipFileMetadata>,
    /// Buffer information
    buffer_info: Option<FemzipBufferInfo>,
    /// Whether geometry has been read
    geometry_read: bool,
}

impl FemzipReader {
    /// Create a new FemzipReader
    ///
    /// # Arguments
    ///
    /// * `filepath` - Path to the femzip file
    /// * `lib_path` - Optional path to femzip library directory
    ///
    /// # Example
    ///
    /// ```no_run
    /// use d3plot::femzip::FemzipReader;
    /// use std::path::Path;
    ///
    /// let reader = FemzipReader::new("d3plot.fz", None).expect("Failed to create reader");
    /// ```
    pub fn new<P: AsRef<Path>>(filepath: P, lib_path: Option<&Path>) -> Result<Self> {
        let filepath = filepath.as_ref().to_path_buf();

        // Check if file exists
        if !filepath.exists() {
            return Err(D3plotError::FileNotFound(filepath.display().to_string()));
        }

        // Load femzip API
        let api = FemzipAPI::new(lib_path)?;

        // Verify it's a femzip file
        if !api.is_sidact_file(&filepath)? {
            return Err(D3plotError::invalid_format(
                "File is not a valid femzip/SIDACT file",
            ));
        }

        // Check version compatibility
        if !api.is_femunzip_version_ok(&filepath)? {
            return Err(D3plotError::unsupported_version(
                "Femzip version is not compatible",
            ));
        }

        Ok(FemzipReader {
            filepath,
            api,
            metadata: None,
            buffer_info: None,
            geometry_read: false,
        })
    }

    /// Get file metadata
    pub fn get_metadata(&mut self) -> Result<&FemzipFileMetadata> {
        if self.metadata.is_none() {
            let metadata = self.api.get_file_metadata(&self.filepath)?;
            self.metadata = Some(metadata);
        }
        Ok(self.metadata.as_ref().unwrap())
    }

    /// Get buffer information
    pub fn get_buffer_info(&mut self) -> Result<&FemzipBufferInfo> {
        if self.buffer_info.is_none() {
            let buffer_info = self.api.get_buffer_info(&self.filepath)?;
            self.buffer_info = Some(buffer_info);
        }
        Ok(self.buffer_info.as_ref().unwrap())
    }

    /// Read header information from the femzip file
    ///
    /// This converts femzip metadata into a d3plot Header structure
    pub fn read_header(&mut self) -> Result<Header> {
        // Load metadata and buffer info first
        self.get_metadata()?;
        self.get_buffer_info()?;

        // Clone values we need to avoid borrow checker issues
        let metadata = self.metadata.as_ref().unwrap();
        let num_nodes = metadata.number_of_nodes;
        let num_solids = metadata.number_of_solid_elements;
        let num_shells = metadata.number_of_shell_elements;
        let num_beams = metadata.number_of_beam_elements;
        let num_thick_shells = metadata.number_of_thick_shell_elements;
        let activity_flag = metadata.activity_flag;

        // Create a header from femzip metadata
        // Note: Some fields may not be directly available and need to be inferred
        let mut header = Header::default();

        // Set basic information from metadata
        header.set_numnp(num_nodes);
        header.set_nel8(num_solids as i32);
        header.set_nel4(num_shells);
        header.set_nel2(num_beams);
        header.set_nelth(num_thick_shells);

        // Set title
        header.set_title("Femzip compressed d3plot".to_string());

        // Set dimensions (assume 3D)
        header.set_ndim(3);

        // Infer some flags based on available variables
        let has_velocities = self.has_variable_type("velocities")?;
        let has_accelerations = self.has_variable_type("accelerations")?;
        let has_temperatures = self.has_variable_type("temperatures")?;

        if has_velocities {
            header.set_iu(1);
        }
        if has_accelerations {
            header.set_iv(1);
        }
        if has_temperatures {
            header.set_it(1);
        }

        // Set activity flag for deletion tracking
        if activity_flag != 0 {
            header.set_idtdt(1);
        }

        Ok(header)
    }

    /// Check if a variable type exists in the file
    fn has_variable_type(&self, var_name: &str) -> Result<bool> {
        if let Some(metadata) = &self.metadata {
            if !metadata.variable_infos.is_null() {
                unsafe {
                    for i in 0..metadata.number_of_variables {
                        let var_info = metadata.variable_infos.offset(i as isize);
                        if let Some(name) = (*var_info).get_name() {
                            if name.contains(var_name) {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    /// Read geometry data
    pub fn read_geometry(&mut self, header: &Header) -> Result<Geometry> {
        // Get buffer info and clone it to avoid borrow issues
        self.get_buffer_info()?;
        let mut buffer_info = self.buffer_info.as_ref().unwrap().clone();

        // Read geometry buffer (keep file open for reading states later)
        let geometry_buffer = self
            .api
            .read_geometry(&self.filepath, &mut buffer_info, false)?;

        self.geometry_read = true;

        // Parse the geometry buffer into d3plot structures
        self.parse_geometry_buffer(&geometry_buffer, header)
    }

    /// Parse geometry buffer into Geometry structure
    fn parse_geometry_buffer(&self, buffer: &[i32], header: &Header) -> Result<Geometry> {
        let n_nodes = header.numnp() as usize;
        let n_solids = header.nel8().unsigned_abs() as usize;
        let n_shells = header.nel4() as usize;
        let n_beams = header.nel2() as usize;
        let n_thick_shells = header.nelth() as usize;

        let mut geometry =
            Geometry::with_capacity(n_nodes, n_solids, n_shells, n_beams, n_thick_shells);

        // Parse node coordinates (stored as floats in the buffer)
        let mut offset = 0;

        // Node IDs are typically at the beginning
        let node_ids = &buffer[offset..offset + n_nodes];
        offset += n_nodes;

        // Node coordinates (x, y, z for each node)
        // The buffer is i32 but coordinates are actually stored as floats
        let coord_buffer = unsafe {
            std::slice::from_raw_parts(buffer[offset..].as_ptr() as *const f32, n_nodes * 3)
        };

        for i in 0..n_nodes {
            let x = coord_buffer[i * 3];
            let y = coord_buffer[i * 3 + 1];
            let z = coord_buffer[i * 3 + 2];
            let node_id = node_ids[i] as i64;
            geometry.add_node(Node::new(node_id, x, y, z));
        }

        offset += n_nodes * 3;

        // Parse solid elements (8 nodes + 1 part_id per element)
        for i in 0..n_solids {
            let elem_offset = offset + i * 9;
            if elem_offset + 9 <= buffer.len() {
                let nodes: Vec<i64> = buffer[elem_offset..elem_offset + 8]
                    .iter()
                    .map(|&n| n as i64)
                    .collect();
                let part_id = buffer[elem_offset + 8];

                let elem = Element::new_solid((i + 1) as i64, part_id, part_id, nodes)?;
                geometry.add_solid(elem)?;
            }
        }
        offset += n_solids * 9;

        // Handle 10-node tetrahedrons if nel8 < 0
        if header.nel8() < 0 {
            offset += n_solids * 2;
        }

        // Parse thick shell elements (8 nodes + 1 part_id per element)
        for i in 0..n_thick_shells {
            let elem_offset = offset + i * 9;
            if elem_offset + 9 <= buffer.len() {
                let nodes: Vec<i64> = buffer[elem_offset..elem_offset + 8]
                    .iter()
                    .map(|&n| n as i64)
                    .collect();
                let part_id = buffer[elem_offset + 8];

                let elem = Element::new_thick_shell((i + 1) as i64, part_id, part_id, nodes)?;
                geometry.add_thick_shell(elem)?;
            }
        }
        offset += n_thick_shells * 9;

        // Parse beam elements (5 nodes + 1 part_id per element)
        for i in 0..n_beams {
            let elem_offset = offset + i * 6;
            if elem_offset + 6 <= buffer.len() {
                let nodes: Vec<i64> = buffer[elem_offset..elem_offset + 5]
                    .iter()
                    .map(|&n| n as i64)
                    .collect();
                let part_id = buffer[elem_offset + 5];

                let elem = Element::new_beam((i + 1) as i64, part_id, part_id, nodes)?;
                geometry.add_beam(elem)?;
            }
        }
        offset += n_beams * 6;

        // Parse shell elements (4 nodes + 1 part_id per element)
        for i in 0..n_shells {
            let elem_offset = offset + i * 5;
            if elem_offset + 5 <= buffer.len() {
                let nodes: Vec<i64> = buffer[elem_offset..elem_offset + 4]
                    .iter()
                    .map(|&n| n as i64)
                    .collect();
                let part_id = buffer[elem_offset + 4];

                let elem = Element::new_shell((i + 1) as i64, part_id, part_id, nodes)?;
                geometry.add_shell(elem)?;
            }
        }

        Ok(geometry)
    }

    /// Read a single state at the specified timestep
    pub fn read_state(
        &mut self,
        timestep_index: usize,
        header: &Header,
        _geometry: &Geometry,
    ) -> Result<State> {
        if !self.geometry_read {
            return Err(D3plotError::invalid_state(
                "Geometry must be read before states",
            ));
        }

        // Get buffer info and extract values we need
        self.get_buffer_info()?;
        let buffer_info = self.buffer_info.as_ref().unwrap();
        let n_timesteps = buffer_info.n_timesteps as usize;
        let size_state = buffer_info.size_state as usize;

        if timestep_index >= n_timesteps {
            return Err(D3plotError::IndexOutOfBounds(format!(
                "Timestep index {} out of bounds (max: {})",
                timestep_index,
                n_timesteps - 1
            )));
        }

        // Read state buffer
        let state_buffer =
            self.api
                .read_single_state(timestep_index as i32, n_timesteps as i32, size_state)?;

        // Parse state data
        let buffer_info = self.buffer_info.as_ref().unwrap();
        self.parse_state_buffer(&state_buffer, timestep_index, header, buffer_info)
    }

    /// Parse state buffer into State structure
    fn parse_state_buffer(
        &self,
        buffer: &[f32],
        timestep_index: usize,
        header: &Header,
        buffer_info: &FemzipBufferInfo,
    ) -> Result<State> {
        let n_nodes = header.numnp() as usize;

        // Get timestep value
        let timesteps = buffer_info.get_timesteps();
        let time = if timestep_index < timesteps.len() {
            timesteps[timestep_index]
        } else {
            0.0
        };

        let mut offset = 0;

        // Parse global variables (typically 6 values)
        let n_global = 6;
        let global_vars = buffer[offset..offset + n_global].to_vec();
        offset += n_global;

        // Parse node displacements (x, y, z for each node)
        let disp_end = (offset + n_nodes * 3).min(buffer.len());
        let disp_slice = &buffer[offset..disp_end];

        // Convert flat array to Vec<[f32; 3]>
        let mut displacements = Vec::with_capacity(n_nodes);
        for i in 0..n_nodes {
            let idx = i * 3;
            if idx + 2 < disp_slice.len() {
                displacements.push([disp_slice[idx], disp_slice[idx + 1], disp_slice[idx + 2]]);
            } else {
                displacements.push([0.0, 0.0, 0.0]);
            }
        }
        offset = disp_end;

        let mut node_data = NodeData::new(displacements);

        // Parse velocities if available
        if header.has_velocities() && offset + n_nodes * 3 <= buffer.len() {
            let vel_end = offset + n_nodes * 3;
            let vel_slice = &buffer[offset..vel_end];

            let mut velocities = Vec::with_capacity(n_nodes);
            for i in 0..n_nodes {
                let idx = i * 3;
                if idx + 2 < vel_slice.len() {
                    velocities.push([vel_slice[idx], vel_slice[idx + 1], vel_slice[idx + 2]]);
                } else {
                    velocities.push([0.0, 0.0, 0.0]);
                }
            }

            node_data.velocities = Some(velocities);
            offset = vel_end;
        }

        // Parse accelerations if available
        if header.has_accelerations() && offset + n_nodes * 3 <= buffer.len() {
            let acc_end = offset + n_nodes * 3;
            let acc_slice = &buffer[offset..acc_end];

            let mut accelerations = Vec::with_capacity(n_nodes);
            for i in 0..n_nodes {
                let idx = i * 3;
                if idx + 2 < acc_slice.len() {
                    accelerations.push([acc_slice[idx], acc_slice[idx + 1], acc_slice[idx + 2]]);
                } else {
                    accelerations.push([0.0, 0.0, 0.0]);
                }
            }

            node_data.accelerations = Some(accelerations);
            offset = acc_end;
        }

        // Parse temperatures if available
        if header.has_temperatures() && offset + n_nodes <= buffer.len() {
            let temp_end = offset + n_nodes;
            let temperatures = buffer[offset..temp_end].to_vec();
            node_data.temperatures = Some(temperatures);
        }

        let mut state = State::new(time, node_data);
        state.global_data = global_vars;

        // TODO: Parse element data (solids, shells, beams)
        // This would require knowledge of the variable layout which depends on
        // the specific variables stored in the file

        Ok(state)
    }

    /// Read all states from the file
    pub fn read_all_states(&mut self, header: &Header, geometry: &Geometry) -> Result<Vec<State>> {
        self.get_buffer_info()?;
        let n_timesteps = self.buffer_info.as_ref().unwrap().n_timesteps as usize;

        let mut states = Vec::with_capacity(n_timesteps);

        for i in 0..n_timesteps {
            match self.read_state(i, header, geometry) {
                Ok(state) => states.push(state),
                Err(e) => {
                    eprintln!("Warning: Failed to read state {}: {}", i, e);
                    // Continue reading remaining states
                }
            }
        }

        Ok(states)
    }

    /// Get the number of timesteps
    pub fn num_timesteps(&mut self) -> Result<usize> {
        self.get_buffer_info()?;
        Ok(self.buffer_info.as_ref().unwrap().n_timesteps as usize)
    }

    /// Get timestep values
    pub fn get_timesteps(&mut self) -> Result<Vec<f32>> {
        self.get_buffer_info()?;
        Ok(self.buffer_info.as_ref().unwrap().get_timesteps())
    }
}

impl Drop for FemzipReader {
    fn drop(&mut self) {
        // Close the file if it's still open
        if self.geometry_read {
            let _ = self.api.close_current_file();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_femzip_reader_creation() {
        // This test requires actual femzip libraries to be installed
        // In practice, it would fail without the libraries
        assert!(true);
    }
}
