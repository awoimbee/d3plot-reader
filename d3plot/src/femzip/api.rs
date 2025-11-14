//! FFI interface to the native femzip library
//!
//! This module provides a Rust interface to the native femzip C library.
//! It handles dynamic library loading and provides safe wrappers around
//! the C API functions.

use crate::error::{D3plotError, Result};
use crate::femzip::types::*;
use std::ffi::CString;
use std::os::raw::{c_char, c_float, c_int};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(unix)]
use libloading::os::unix::Library as PlatformLibrary;
#[cfg(windows)]
use libloading::os::windows::Library as PlatformLibrary;

/// Function pointer types for femzip C API
type FnHasFemunziplibLicense = unsafe extern "C" fn() -> c_int;
type FnIsSidactFile = unsafe extern "C" fn(*const c_char) -> c_int;
type FnGetFileMetadata =
    unsafe extern "C" fn(*const c_char, *mut FemzipFileMetadata) -> FemzipError;
type FnFreeVariableArray = unsafe extern "C" fn(*mut FemzipFileMetadata) -> i32;
type FnGetBufferInfo = unsafe extern "C" fn(*const c_char, *mut FemzipBufferInfo) -> FemzipError;
type FnReadGeometry =
    unsafe extern "C" fn(*const c_char, *mut FemzipBufferInfo, *mut i32, i32) -> FemzipError;
type FnReadVariables =
    unsafe extern "C" fn(*mut c_float, c_int, c_int, *mut FemzipFileMetadata) -> FemzipError;
type FnIsFemunzipVersionOk = unsafe extern "C" fn(*const c_char, *mut c_int) -> FemzipError;
type FnGetFemzipStatus = unsafe extern "C" fn() -> FemzipAPIStatus;
type FnGetPartTitles = unsafe extern "C" fn(*const c_char, *mut i32, i32) -> FemzipError;
type FnFinishReadingStates = unsafe extern "C" fn(*mut i32, i64) -> FemzipError;
type FnCloseCurrentFile = unsafe extern "C" fn() -> FemzipError;
type FnReadSingleState = unsafe extern "C" fn(i32, i32, *mut c_float, i64) -> FemzipError;
type FnReadActivity = unsafe extern "C" fn(i32, i32, *mut c_float) -> FemzipError;
type FnFreeBufferInfo = unsafe extern "C" fn(*mut FemzipBufferInfo) -> i32;

/// Femzip API wrapper providing safe access to the native library
pub struct FemzipAPI {
    /// Loaded library handle
    _library: Option<Arc<PlatformLibrary>>,

    /// Function pointers
    has_license: Option<FnHasFemunziplibLicense>,
    is_sidact_file: Option<FnIsSidactFile>,
    get_file_metadata: Option<FnGetFileMetadata>,
    free_variable_array: Option<FnFreeVariableArray>,
    get_buffer_info: Option<FnGetBufferInfo>,
    read_geometry: Option<FnReadGeometry>,
    read_variables: Option<FnReadVariables>,
    is_version_ok: Option<FnIsFemunzipVersionOk>,
    get_status: Option<FnGetFemzipStatus>,
    get_part_titles: Option<FnGetPartTitles>,
    finish_reading_states: Option<FnFinishReadingStates>,
    close_current_file: Option<FnCloseCurrentFile>,
    read_single_state: Option<FnReadSingleState>,
    read_activity: Option<FnReadActivity>,
    free_buffer_info: Option<FnFreeBufferInfo>,
}

impl FemzipAPI {
    /// Create a new FemzipAPI by loading the native libraries
    ///
    /// # Arguments
    ///
    /// * `lib_path` - Optional path to the femzip library directory.
    ///                If None, attempts to find libraries in standard locations.
    ///
    /// # Returns
    ///
    /// Returns Ok(FemzipAPI) if successful, or an error if libraries cannot be loaded.
    pub fn new(lib_path: Option<&Path>) -> Result<Self> {
        let library = Self::load_library(lib_path)?;

        // Load all function symbols
        unsafe {
            let has_license = library
                .get::<FnHasFemunziplibLicense>(b"has_femunziplib_license\0")
                .ok()
                .map(|sym| *sym);

            let is_sidact_file = library
                .get::<FnIsSidactFile>(b"is_sidact_file\0")
                .ok()
                .map(|sym| *sym);

            let get_file_metadata = library
                .get::<FnGetFileMetadata>(b"get_file_metadata\0")
                .ok()
                .map(|sym| *sym);

            let free_variable_array = library
                .get::<FnFreeVariableArray>(b"free_variable_array\0")
                .ok()
                .map(|sym| *sym);

            let get_buffer_info = library
                .get::<FnGetBufferInfo>(b"get_buffer_info\0")
                .ok()
                .map(|sym| *sym);

            let read_geometry = library
                .get::<FnReadGeometry>(b"read_geometry\0")
                .ok()
                .map(|sym| *sym);

            let read_variables = library
                .get::<FnReadVariables>(b"read_variables\0")
                .ok()
                .map(|sym| *sym);

            let is_version_ok = library
                .get::<FnIsFemunzipVersionOk>(b"is_femunzip_version_ok\0")
                .ok()
                .map(|sym| *sym);

            let get_status = library
                .get::<FnGetFemzipStatus>(b"get_femzip_status\0")
                .ok()
                .map(|sym| *sym);

            let get_part_titles = library
                .get::<FnGetPartTitles>(b"get_part_titles\0")
                .ok()
                .map(|sym| *sym);

            let finish_reading_states = library
                .get::<FnFinishReadingStates>(b"finish_reading_states\0")
                .ok()
                .map(|sym| *sym);

            let close_current_file = library
                .get::<FnCloseCurrentFile>(b"close_current_file\0")
                .ok()
                .map(|sym| *sym);

            let read_single_state = library
                .get::<FnReadSingleState>(b"read_single_state\0")
                .ok()
                .map(|sym| *sym);

            let read_activity = library
                .get::<FnReadActivity>(b"read_activity\0")
                .ok()
                .map(|sym| *sym);

            let free_buffer_info = library
                .get::<FnFreeBufferInfo>(b"free_buffer_info\0")
                .ok()
                .map(|sym| *sym);

            Ok(FemzipAPI {
                _library: Some(Arc::new(library)),
                has_license,
                is_sidact_file,
                get_file_metadata,
                free_variable_array,
                get_buffer_info,
                read_geometry,
                read_variables,
                is_version_ok,
                get_status,
                get_part_titles,
                finish_reading_states,
                close_current_file,
                read_single_state,
                read_activity,
                free_buffer_info,
            })
        }
    }

    /// Load the femzip library from the specified path or standard locations
    fn load_library(lib_path: Option<&Path>) -> Result<PlatformLibrary> {
        #[cfg(unix)]
        let lib_name = "api_extended.so";
        #[cfg(windows)]
        let lib_name = "api_extended.dll";

        // Try provided path first
        if let Some(path) = lib_path {
            let full_path = path.join(lib_name);
            if full_path.exists() {
                return unsafe {
                    PlatformLibrary::new(&full_path).map_err(|e| {
                        D3plotError::invalid_format(format!("Failed to load femzip library: {}", e))
                    })
                };
            }
        }

        // Try standard locations
        let search_paths = Self::get_standard_library_paths();

        for path in search_paths {
            let full_path = path.join(lib_name);
            if full_path.exists() {
                if let Ok(lib) = unsafe { PlatformLibrary::new(&full_path) } {
                    return Ok(lib);
                }
            }
        }

        Err(D3plotError::invalid_format(
            "Femzip library not found. Please specify library path or install femzip libraries.",
        ))
    }

    /// Get standard library search paths
    fn get_standard_library_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();

        // Check environment variable
        if let Ok(path) = std::env::var("FEMZIP_LIB_PATH") {
            paths.push(PathBuf::from(path));
        }

        // Check relative to executable
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                paths.push(parent.join("lib"));
                paths.push(parent.join("femzip"));
            }
        }

        // System paths
        #[cfg(unix)]
        {
            paths.push(PathBuf::from("/usr/lib"));
            paths.push(PathBuf::from("/usr/local/lib"));
            paths.push(PathBuf::from("/opt/femzip/lib"));
        }

        #[cfg(windows)]
        {
            if let Ok(program_files) = std::env::var("PROGRAMFILES") {
                paths.push(PathBuf::from(program_files).join("femzip").join("lib"));
            }
        }

        paths
    }

    /// Check if femzip license is available
    pub fn has_femunziplib_license(&self) -> bool {
        if let Some(func) = self.has_license {
            unsafe { func() == 1 }
        } else {
            false
        }
    }

    /// Check if a file is a SIDACT/femzip file
    pub fn is_sidact_file(&self, filepath: &Path) -> Result<bool> {
        let func = self
            .is_sidact_file
            .ok_or_else(|| D3plotError::invalid_format("is_sidact_file function not available"))?;

        let path_cstr = CString::new(filepath.to_string_lossy().as_bytes())
            .map_err(|e| D3plotError::invalid_format(format!("Invalid path: {}", e)))?;

        let result = unsafe { func(path_cstr.as_ptr()) };
        Ok(result == 1)
    }

    /// Get file metadata including variable information
    pub fn get_file_metadata(&self, filepath: &Path) -> Result<FemzipFileMetadata> {
        let func = self.get_file_metadata.ok_or_else(|| {
            D3plotError::invalid_format("get_file_metadata function not available")
        })?;

        let path_cstr = CString::new(filepath.to_string_lossy().as_bytes())
            .map_err(|e| D3plotError::invalid_format(format!("Invalid path: {}", e)))?;

        let mut metadata = FemzipFileMetadata::default();

        let error = unsafe { func(path_cstr.as_ptr(), &mut metadata) };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to get file metadata: {}",
                msg
            )));
        }

        Ok(metadata)
    }

    /// Get buffer size information
    pub fn get_buffer_info(&self, filepath: &Path) -> Result<FemzipBufferInfo> {
        let func = self
            .get_buffer_info
            .ok_or_else(|| D3plotError::invalid_format("get_buffer_info function not available"))?;

        let path_cstr = CString::new(filepath.to_string_lossy().as_bytes())
            .map_err(|e| D3plotError::invalid_format(format!("Invalid path: {}", e)))?;

        let mut buffer_info = FemzipBufferInfo::default();

        let error = unsafe { func(path_cstr.as_ptr(), &mut buffer_info) };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to get buffer info: {}",
                msg
            )));
        }

        Ok(buffer_info)
    }

    /// Read geometry data from the file
    pub fn read_geometry(
        &self,
        filepath: &Path,
        buffer_info: &mut FemzipBufferInfo,
        close_file: bool,
    ) -> Result<Vec<i32>> {
        let func = self
            .read_geometry
            .ok_or_else(|| D3plotError::invalid_format("read_geometry function not available"))?;

        let path_cstr = CString::new(filepath.to_string_lossy().as_bytes())
            .map_err(|e| D3plotError::invalid_format(format!("Invalid path: {}", e)))?;

        let buffer_size = (buffer_info.size_geometry + buffer_info.size_titles) as usize;
        let mut buffer = vec![0i32; buffer_size];

        let close_flag = if close_file { 1 } else { 0 };

        let error = unsafe {
            func(
                path_cstr.as_ptr(),
                buffer_info,
                buffer.as_mut_ptr(),
                close_flag,
            )
        };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to read geometry: {}",
                msg
            )));
        }

        Ok(buffer)
    }

    /// Read a single state
    pub fn read_single_state(
        &self,
        i_timestep: i32,
        n_timesteps: i32,
        buffer_size: usize,
    ) -> Result<Vec<f32>> {
        let func = self.read_single_state.ok_or_else(|| {
            D3plotError::invalid_format("read_single_state function not available")
        })?;

        let mut buffer = vec![0.0f32; buffer_size];

        let error = unsafe {
            func(
                i_timestep,
                n_timesteps,
                buffer.as_mut_ptr(),
                buffer_size as i64,
            )
        };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to read state: {}",
                msg
            )));
        }

        Ok(buffer)
    }

    /// Close the currently open file
    pub fn close_current_file(&self) -> Result<()> {
        let func = self.close_current_file.ok_or_else(|| {
            D3plotError::invalid_format("close_current_file function not available")
        })?;

        let error = unsafe { func() };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to close file: {}",
                msg
            )));
        }

        Ok(())
    }

    /// Get the current API status
    pub fn get_femzip_status(&self) -> Result<FemzipAPIStatus> {
        let func = self.get_status.ok_or_else(|| {
            D3plotError::invalid_format("get_femzip_status function not available")
        })?;

        let status = unsafe { func() };
        Ok(status)
    }

    /// Check if femunzip version is compatible
    pub fn is_femunzip_version_ok(&self, filepath: &Path) -> Result<bool> {
        let func = self.is_version_ok.ok_or_else(|| {
            D3plotError::invalid_format("is_femunzip_version_ok function not available")
        })?;

        let path_cstr = CString::new(filepath.to_string_lossy().as_bytes())
            .map_err(|e| D3plotError::invalid_format(format!("Invalid path: {}", e)))?;

        let mut is_ok: c_int = -1;

        let error = unsafe { func(path_cstr.as_ptr(), &mut is_ok) };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to check version: {}",
                msg
            )));
        }

        Ok(is_ok == 1)
    }

    /// Read activity/deletion information for a timestep
    pub fn read_activity(&self, i_timestep: i32, buffer_size: usize) -> Result<Vec<f32>> {
        let func = self
            .read_activity
            .ok_or_else(|| D3plotError::invalid_format("read_activity function not available"))?;

        let mut buffer = vec![0.0f32; buffer_size];

        let error = unsafe { func(i_timestep, buffer_size as i32, buffer.as_mut_ptr()) };

        if error.is_error() {
            let msg = error
                .message()
                .unwrap_or_else(|| "Unknown error".to_string());
            return Err(D3plotError::invalid_format(format!(
                "Failed to read activity: {}",
                msg
            )));
        }

        Ok(buffer)
    }
}

// FemzipAPI is not Send/Sync by default due to function pointers
// This is intentional as the underlying C library has global state
unsafe impl Send for FemzipAPI {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_paths() {
        let paths = FemzipAPI::get_standard_library_paths();
        assert!(!paths.is_empty());
    }
}
