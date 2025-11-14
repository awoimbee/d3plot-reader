//! FFI types for femzip library
//!
//! This module contains Rust representations of C structures used by the femzip library.
//! These structures must maintain binary compatibility with the native femzip library.

use std::os::raw::{c_char, c_float};

// Use standard sized integer types for FFI
pub(crate) type CInt32 = i32;
pub(crate) type CInt64 = i64;
pub(crate) type CUint64 = u64;

/// Femzip error structure from C API
#[repr(C)]
#[derive(Debug, Clone)]
pub struct FemzipError {
    /// Error code (0 = success, non-zero = error)
    pub ier: CInt32,
    /// Error message pointer
    pub msg: *const c_char,
}

impl Default for FemzipError {
    fn default() -> Self {
        FemzipError {
            ier: 0,
            msg: std::ptr::null(),
        }
    }
}

impl FemzipError {
    /// Check if this represents an error
    pub fn is_error(&self) -> bool {
        self.ier != 0
    }

    /// Get the error message as a string
    pub fn message(&self) -> Option<String> {
        if self.msg.is_null() {
            return None;
        }
        unsafe {
            let cstr = std::ffi::CStr::from_ptr(self.msg);
            cstr.to_str().ok().map(|s| s.to_string())
        }
    }
}

/// Variable information structure
#[repr(C)]
#[derive(Debug, Clone)]
pub struct VariableInfo {
    /// Index of the variable
    pub var_index: CInt32,
    /// Name of the variable
    pub name: *const c_char,
    /// Variable type/category (see FemzipVariableCategory)
    pub var_type: CInt32,
    /// Array size of the field variable
    pub var_size: CInt32,
}

impl VariableInfo {
    /// Get the variable name as a string
    pub fn get_name(&self) -> Option<String> {
        if self.name.is_null() {
            return None;
        }
        unsafe {
            let cstr = std::ffi::CStr::from_ptr(self.name);
            cstr.to_str().ok().map(|s| s.to_string())
        }
    }
}

/// Femzip file metadata structure
#[repr(C)]
#[derive(Debug)]
pub struct FemzipFileMetadata {
    /// Version of the zip format
    pub version_zip: c_float,
    /// Activity flag (element deletion tracking)
    pub activity_flag: CInt32,
    /// Number of variables in the file
    pub number_of_variables: CInt32,
    /// Number of nodes
    pub number_of_nodes: CInt32,
    /// Number of solid elements (8-node hexahedrals)
    pub number_of_solid_elements: CInt32,
    /// Number of thick shell elements
    pub number_of_thick_shell_elements: CInt32,
    /// Number of 1D elements (beams, bars, etc.)
    pub number_of_1d_elements: CInt32,
    /// Number of tool elements
    pub number_of_tool_elements: CInt32,
    /// Number of shell elements (4-node quads/tris)
    pub number_of_shell_elements: CInt32,
    /// Number of solid element neighbors
    pub number_of_solid_element_neighbors: CInt32,
    /// Number of RBE element neighbors
    pub number_of_rbe_element_neighbors: CInt32,
    /// Number of bar elements
    pub number_of_bar_elements: CInt32,
    /// Number of beam elements
    pub number_of_beam_elements: CInt32,
    /// Number of plotel elements
    pub number_of_plotel_elements: CInt32,
    /// Number of spring elements
    pub number_of_spring_elements: CInt32,
    /// Number of damper elements
    pub number_of_damper_elements: CInt32,
    /// Number of joint elements
    pub number_of_joint_elements: CInt32,
    /// Number of joint element neighbors
    pub number_of_joint_element_neighbors: CInt32,
    /// Number of bar element neighbors
    pub number_of_bar_element_neighbors: CInt32,
    /// Number of beam cross-section elements
    pub number_of_beamcross_elements: CInt32,
    /// Number of spotweld elements
    pub number_of_spotweld_elements: CInt32,
    /// Number of rigid body elements
    pub number_of_rbe_elements: CInt32,
    /// Number of 20-node hexahedral elements
    pub number_of_hexa20_elements: CInt32,
    /// Number of rigid shell elements
    pub number_of_rigid_shell_elements: CInt32,
    /// Number of timesteps
    pub number_of_timesteps: CInt32,
    /// Pointer to array of variable information
    pub variable_infos: *mut VariableInfo,
}

impl Default for FemzipFileMetadata {
    fn default() -> Self {
        FemzipFileMetadata {
            version_zip: 0.0,
            activity_flag: 0,
            number_of_variables: 0,
            number_of_nodes: 0,
            number_of_solid_elements: 0,
            number_of_thick_shell_elements: 0,
            number_of_1d_elements: 0,
            number_of_tool_elements: 0,
            number_of_shell_elements: 0,
            number_of_solid_element_neighbors: 0,
            number_of_rbe_element_neighbors: 0,
            number_of_bar_elements: 0,
            number_of_beam_elements: 0,
            number_of_plotel_elements: 0,
            number_of_spring_elements: 0,
            number_of_damper_elements: 0,
            number_of_joint_elements: 0,
            number_of_joint_element_neighbors: 0,
            number_of_bar_element_neighbors: 0,
            number_of_beamcross_elements: 0,
            number_of_spotweld_elements: 0,
            number_of_rbe_elements: 0,
            number_of_hexa20_elements: 0,
            number_of_rigid_shell_elements: 0,
            number_of_timesteps: 0,
            variable_infos: std::ptr::null_mut(),
        }
    }
}

/// Buffer information structure describing required buffer sizes
#[repr(C)]
#[derive(Debug, Clone)]
pub struct FemzipBufferInfo {
    /// Number of timesteps
    pub n_timesteps: CUint64,
    /// Pointer to array of timestep values
    pub timesteps: *mut c_float,
    /// Size of the geometry buffer
    pub size_geometry: CUint64,
    /// Size of the state buffer
    pub size_state: CUint64,
    /// Size for displacement array
    pub size_displacement: CUint64,
    /// Size for activity/deletion array
    pub size_activity: CUint64,
    /// Size of post region
    pub size_post: CUint64,
    /// Size of titles region
    pub size_titles: CUint64,
}

impl Default for FemzipBufferInfo {
    fn default() -> Self {
        FemzipBufferInfo {
            n_timesteps: 0,
            timesteps: std::ptr::null_mut(),
            size_geometry: 0,
            size_state: 0,
            size_displacement: 0,
            size_activity: 0,
            size_post: 0,
            size_titles: 0,
        }
    }
}

impl FemzipBufferInfo {
    /// Get timestep values as a Vec
    pub fn get_timesteps(&self) -> Vec<f32> {
        if self.timesteps.is_null() || self.n_timesteps == 0 {
            return Vec::new();
        }

        unsafe { std::slice::from_raw_parts(self.timesteps, self.n_timesteps as usize).to_vec() }
    }
}

/// API status structure tracking the state of femzip processing
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FemzipAPIStatus {
    /// Whether a file is currently open
    pub is_file_open: CInt32,
    /// Whether geometry has been read
    pub is_geometry_read: CInt32,
    /// Whether state reading has started
    pub is_states_open: CInt32,
    /// Current timestep state counter
    pub i_timestep_state: CInt32,
    /// Current timestep activity counter
    pub i_timestep_activity: CInt32,
}

impl Default for FemzipAPIStatus {
    fn default() -> Self {
        FemzipAPIStatus {
            is_file_open: 0,
            is_geometry_read: 0,
            is_states_open: 0,
            i_timestep_state: -1,
            i_timestep_activity: -1,
        }
    }
}

impl FemzipAPIStatus {
    /// Check if a file is currently open
    pub fn file_is_open(&self) -> bool {
        self.is_file_open != 0
    }

    /// Check if geometry has been read
    pub fn geometry_is_read(&self) -> bool {
        self.is_geometry_read != 0
    }

    /// Check if states are being processed
    pub fn states_are_open(&self) -> bool {
        self.is_states_open != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_femzip_error_default() {
        let err = FemzipError::default();
        assert!(!err.is_error());
        assert_eq!(err.ier, 0);
    }

    #[test]
    fn test_api_status_default() {
        let status = FemzipAPIStatus::default();
        assert!(!status.file_is_open());
        assert!(!status.geometry_is_read());
        assert!(!status.states_are_open());
    }

    #[test]
    fn test_buffer_info_default() {
        let info = FemzipBufferInfo::default();
        assert_eq!(info.n_timesteps, 0);
        assert_eq!(info.size_geometry, 0);
        assert_eq!(info.size_state, 0);
    }
}
