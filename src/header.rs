//! Header module for d3plot files
//!
//! This module handles parsing and storing the header information from d3plot files.
//! The header contains metadata about the simulation, including the number of nodes,
//! elements, time steps, and various control flags.

use crate::error::{D3plotError, Result};
use std::fmt;

/// Header structure containing metadata from the d3plot file
#[derive(Debug, Clone)]
pub struct Header {
    /// Title of the simulation (up to 10 lines, 80 characters each)
    title: String,

    /// Runtime in seconds
    runtime: f32,

    /// File type indicator
    file_type: i32,

    /// Source version (LS-DYNA version)
    source_version: i32,

    /// Release version
    release_version: String,

    /// Version number
    version: f32,

    /// Number of dimensions (NDIM)
    ndim: i32,

    /// Number of nodes (NUMNP)
    numnp: i32,

    /// Indicator for rigid road surface (ICODE)
    icode: i32,

    /// Number of time steps in this file (NGLBV)
    nglbv: i32,

    /// Flag for temperatures (IT)
    it: i32,

    /// Flag for velocities (IU)
    iu: i32,

    /// Flag for accelerations (IV)
    iv: i32,

    /// Flag for element deletion (IDTDT)
    idtdt: i32,

    /// Extra data flag
    extra: i32,

    /// Number of solid elements (NEL8)
    nel8: i32,

    /// Number of thick shell elements (NELTH)
    nelth: i32,

    /// Number of beam elements (NEL2)
    nel2: i32,

    /// Number of shell elements (NEL4)
    nel4: i32,

    /// Number of stress/strain components for solids
    nv3d: i32,

    /// Number of history variables for solids
    nv3dt: i32,

    /// Number of stress/strain components for thick shells
    nv1d: i32,

    /// Number of stress/strain components for beams
    nv2d: i32,

    /// Number of integration points for shells
    neiph: i32,

    /// Number of integration points for solids
    neips: i32,

    /// Max number of history variables for shells
    maxint: i32,

    /// Number of material types
    nmsph: i32,

    /// Number of SPH nodes
    ngpsph: i32,

    /// Number of airbag particles
    narbs: i32,

    /// Element connectivity format
    ioshl1: i32,

    /// Plastic strain flag
    ioshl2: i32,

    /// Shell forces flag
    ioshl3: i32,

    /// Thick shell stress/strain flag
    ioshl4: i32,

    /// Number of additional node variables
    extra_node: i32,

    /// Number of additional element variables
    extra_elem: i32,

    /// 64-bit IDs flag
    has_64bit_ids: bool,

    /// Number of rigid bodies
    numrbs: i32,

    /// Number of rigid shells
    nmmat: i32,

    /// Words per state
    words_per_state: i32,
}

impl Header {
    /// Create a new header with default values
    pub fn new() -> Self {
        Header {
            title: String::new(),
            runtime: 0.0,
            file_type: 0,
            source_version: 0,
            release_version: String::new(),
            version: 0.0,
            ndim: 3,
            numnp: 0,
            icode: 0,
            nglbv: 0,
            it: 0,
            iu: 0,
            iv: 0,
            idtdt: 0,
            extra: 0,
            nel8: 0,
            nelth: 0,
            nel2: 0,
            nel4: 0,
            nv3d: 0,
            nv3dt: 0,
            nv1d: 0,
            nv2d: 0,
            neiph: 0,
            neips: 0,
            maxint: 0,
            nmsph: 0,
            ngpsph: 0,
            narbs: 0,
            ioshl1: 0,
            ioshl2: 0,
            ioshl3: 0,
            ioshl4: 0,
            extra_node: 0,
            extra_elem: 0,
            has_64bit_ids: false,
            numrbs: 0,
            nmmat: 0,
            words_per_state: 0,
        }
    }

    /// Get the title of the simulation
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Set the title
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    /// Get the runtime
    pub fn runtime(&self) -> f32 {
        self.runtime
    }

    /// Set the runtime
    pub fn set_runtime(&mut self, runtime: f32) {
        self.runtime = runtime;
    }

    /// Get the number of dimensions
    pub fn ndim(&self) -> i32 {
        self.ndim
    }

    /// Set the number of dimensions
    pub fn set_ndim(&mut self, ndim: i32) {
        self.ndim = ndim;
    }

    /// Get the number of nodes
    pub fn numnp(&self) -> i32 {
        self.numnp
    }

    /// Set the number of nodes
    pub fn set_numnp(&mut self, numnp: i32) {
        self.numnp = numnp;
    }

    /// Get the number of solid elements
    pub fn nel8(&self) -> i32 {
        self.nel8
    }

    /// Set the number of solid elements
    pub fn set_nel8(&mut self, nel8: i32) {
        self.nel8 = nel8;
    }

    /// Get the number of thick shell elements
    pub fn nelth(&self) -> i32 {
        self.nelth
    }

    /// Set the number of thick shell elements
    pub fn set_nelth(&mut self, nelth: i32) {
        self.nelth = nelth;
    }

    /// Get the number of beam elements
    pub fn nel2(&self) -> i32 {
        self.nel2
    }

    /// Set the number of beam elements
    pub fn set_nel2(&mut self, nel2: i32) {
        self.nel2 = nel2;
    }

    /// Get the number of shell elements
    pub fn nel4(&self) -> i32 {
        self.nel4
    }

    /// Set the number of shell elements
    pub fn set_nel4(&mut self, nel4: i32) {
        self.nel4 = nel4;
    }

    /// Get the number of stress/strain components for solids
    pub fn nv3d(&self) -> i32 {
        self.nv3d
    }

    /// Set the number of stress/strain components for solids
    pub fn set_nv3d(&mut self, nv3d: i32) {
        self.nv3d = nv3d;
    }

    /// Get the number of history variables for solids
    pub fn nv3dt(&self) -> i32 {
        self.nv3dt
    }

    /// Set the number of history variables for solids
    pub fn set_nv3dt(&mut self, nv3dt: i32) {
        self.nv3dt = nv3dt;
    }

    /// Get the number of stress/strain components for thick shells
    pub fn nv1d(&self) -> i32 {
        self.nv1d
    }

    /// Set the number of stress/strain components for thick shells
    pub fn set_nv1d(&mut self, nv1d: i32) {
        self.nv1d = nv1d;
    }

    /// Get the number of stress/strain components for beams
    pub fn nv2d(&self) -> i32 {
        self.nv2d
    }

    /// Set the number of stress/strain components for beams
    pub fn set_nv2d(&mut self, nv2d: i32) {
        self.nv2d = nv2d;
    }

    /// Get the number of integration points for shells
    pub fn neiph(&self) -> i32 {
        self.neiph
    }

    /// Set the number of integration points for shells
    pub fn set_neiph(&mut self, neiph: i32) {
        self.neiph = neiph;
    }

    /// Get the number of integration points for solids
    pub fn neips(&self) -> i32 {
        self.neips
    }

    /// Set the number of integration points for solids
    pub fn set_neips(&mut self, neips: i32) {
        self.neips = neips;
    }

    /// Get the maximum number of history variables for shells
    pub fn maxint(&self) -> i32 {
        self.maxint
    }

    /// Set the maximum number of history variables for shells
    pub fn set_maxint(&mut self, maxint: i32) {
        self.maxint = maxint;
    }

    /// Get the file type indicator
    pub fn file_type(&self) -> i32 {
        self.file_type
    }

    /// Set the file type
    pub fn set_file_type(&mut self, file_type: i32) {
        self.file_type = file_type;
    }

    /// Get the source version
    pub fn source_version(&self) -> i32 {
        self.source_version
    }

    /// Set the source version
    pub fn set_source_version(&mut self, version: i32) {
        self.source_version = version;
    }

    /// Get the release version
    pub fn release_version(&self) -> &str {
        &self.release_version
    }

    /// Set the release version
    pub fn set_release_version(&mut self, version: String) {
        self.release_version = version;
    }

    /// Get the version number
    pub fn version(&self) -> f32 {
        self.version
    }

    /// Set the version number
    pub fn set_version(&mut self, version: f32) {
        self.version = version;
    }

    /// Check if file has temperatures
    pub fn has_temperatures(&self) -> bool {
        self.it != 0
    }

    /// Set temperature flag
    pub fn set_it(&mut self, it: i32) {
        self.it = it;
    }

    /// Get temperature flag
    pub fn it(&self) -> i32 {
        self.it
    }

    /// Check if file has velocities
    pub fn has_velocities(&self) -> bool {
        self.iu != 0
    }

    /// Set velocity flag
    pub fn set_iu(&mut self, iu: i32) {
        self.iu = iu;
    }

    /// Get velocity flag
    pub fn iu(&self) -> i32 {
        self.iu
    }

    /// Check if file has accelerations
    pub fn has_accelerations(&self) -> bool {
        self.iv != 0
    }

    /// Set acceleration flag
    pub fn set_iv(&mut self, iv: i32) {
        self.iv = iv;
    }

    /// Get acceleration flag
    pub fn iv(&self) -> i32 {
        self.iv
    }

    /// Check if element deletion is tracked
    pub fn has_element_deletion(&self) -> bool {
        self.idtdt != 0
    }

    /// Set element deletion flag
    pub fn set_idtdt(&mut self, idtdt: i32) {
        self.idtdt = idtdt;
    }

    /// Get element deletion flag
    pub fn idtdt(&self) -> i32 {
        self.idtdt
    }

    /// Get the icode value
    pub fn icode(&self) -> i32 {
        self.icode
    }

    /// Set the icode value
    pub fn set_icode(&mut self, icode: i32) {
        self.icode = icode;
    }

    /// Get nglbv
    pub fn nglbv(&self) -> i32 {
        self.nglbv
    }

    /// Set nglbv
    pub fn set_nglbv(&mut self, nglbv: i32) {
        self.nglbv = nglbv;
    }

    /// Get extra flag
    pub fn extra(&self) -> i32 {
        self.extra
    }

    /// Set extra flag
    pub fn set_extra(&mut self, extra: i32) {
        self.extra = extra;
    }

    /// Get number of SPH nodes
    pub fn nmsph(&self) -> i32 {
        self.nmsph
    }

    /// Set number of SPH nodes
    pub fn set_nmsph(&mut self, nmsph: i32) {
        self.nmsph = nmsph;
    }

    /// Get number of SPH elements
    pub fn ngpsph(&self) -> i32 {
        self.ngpsph
    }

    /// Set number of SPH elements
    pub fn set_ngpsph(&mut self, ngpsph: i32) {
        self.ngpsph = ngpsph;
    }

    /// Get number of airbag particles
    pub fn narbs(&self) -> i32 {
        self.narbs
    }

    /// Set number of airbag particles
    pub fn set_narbs(&mut self, narbs: i32) {
        self.narbs = narbs;
    }

    /// Get shell format flag
    pub fn ioshl1(&self) -> i32 {
        self.ioshl1
    }

    /// Set shell format flag
    pub fn set_ioshl1(&mut self, ioshl1: i32) {
        self.ioshl1 = ioshl1;
    }

    /// Get plastic strain flag
    pub fn ioshl2(&self) -> i32 {
        self.ioshl2
    }

    /// Set plastic strain flag
    pub fn set_ioshl2(&mut self, ioshl2: i32) {
        self.ioshl2 = ioshl2;
    }

    /// Get shell forces flag
    pub fn ioshl3(&self) -> i32 {
        self.ioshl3
    }

    /// Set shell forces flag
    pub fn set_ioshl3(&mut self, ioshl3: i32) {
        self.ioshl3 = ioshl3;
    }

    /// Get thick shell stress/strain flag
    pub fn ioshl4(&self) -> i32 {
        self.ioshl4
    }

    /// Set thick shell stress/strain flag
    pub fn set_ioshl4(&mut self, ioshl4: i32) {
        self.ioshl4 = ioshl4;
    }

    /// Get number of additional node variables
    pub fn extra_node(&self) -> i32 {
        self.extra_node
    }

    /// Set number of additional node variables
    pub fn set_extra_node(&mut self, extra_node: i32) {
        self.extra_node = extra_node;
    }

    /// Get number of additional element variables
    pub fn extra_elem(&self) -> i32 {
        self.extra_elem
    }

    /// Set number of additional element variables
    pub fn set_extra_elem(&mut self, extra_elem: i32) {
        self.extra_elem = extra_elem;
    }

    /// Check if file uses 64-bit IDs
    pub fn has_64bit_ids(&self) -> bool {
        self.has_64bit_ids
    }

    /// Set 64-bit IDs flag
    pub fn set_has_64bit_ids(&mut self, has_64bit: bool) {
        self.has_64bit_ids = has_64bit;
    }

    /// Get number of rigid bodies
    pub fn numrbs(&self) -> i32 {
        self.numrbs
    }

    /// Set number of rigid bodies
    pub fn set_numrbs(&mut self, numrbs: i32) {
        self.numrbs = numrbs;
    }

    /// Get number of rigid shells
    pub fn nmmat(&self) -> i32 {
        self.nmmat
    }

    /// Set number of rigid shells
    pub fn set_nmmat(&mut self, nmmat: i32) {
        self.nmmat = nmmat;
    }

    /// Get words per state
    pub fn words_per_state(&self) -> i32 {
        self.words_per_state
    }

    /// Set words per state
    pub fn set_words_per_state(&mut self, words: i32) {
        self.words_per_state = words;
    }

    /// Calculate the total number of elements
    pub fn total_elements(&self) -> i32 {
        self.nel8 + self.nelth + self.nel2 + self.nel4
    }

    /// Check if the header is valid
    pub fn validate(&self) -> Result<()> {
        if self.numnp < 0 {
            return Err(D3plotError::invalid_header(format!(
                "Invalid number of nodes: {}",
                self.numnp
            )));
        }

        if self.nel8 < 0 || self.nel4 < 0 || self.nel2 < 0 || self.nelth < 0 {
            return Err(D3plotError::invalid_header(
                "Invalid number of elements (negative count)",
            ));
        }

        // Normalize ndim according to d3plot specification
        // ndim can be 2-9 with special meanings:
        // 2, 3: actual dimensions
        // 4: 3D with unpacked connectivity
        // 5, 7: 3D with material type section
        // 6: 3D with rigid road surface (actually 5 < ndim < 8)
        // 8, 9: 3D with rigid body data
        let normalized_ndim = match self.ndim {
            2 => 2,
            3 => 3,
            4 => 3,     // unpacked connectivity
            5 | 7 => 3, // material type section
            6 => 3,     // rigid road surface
            8 | 9 => 3, // rigid body data
            _ => {
                return Err(D3plotError::invalid_header(format!(
                    "Invalid number of dimensions: {}",
                    self.ndim
                )));
            }
        };

        // Keep the original ndim value but validate it's in valid range
        if normalized_ndim != 2 && normalized_ndim != 3 {
            return Err(D3plotError::invalid_header(format!(
                "Invalid number of dimensions: {} (normalized to {})",
                self.ndim, normalized_ndim
            )));
        }

        Ok(())
    }
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Header {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "D3plot Header:")?;
        writeln!(f, "  Title: {}", self.title)?;
        writeln!(f, "  Runtime: {:.6} s", self.runtime)?;
        writeln!(f, "  Dimensions: {}", self.ndim)?;
        writeln!(f, "  Nodes: {}", self.numnp)?;
        writeln!(f, "  Solid Elements: {}", self.nel8)?;
        writeln!(f, "  Shell Elements: {}", self.nel4)?;
        writeln!(f, "  Beam Elements: {}", self.nel2)?;
        writeln!(f, "  Thick Shell Elements: {}", self.nelth)?;
        writeln!(f, "  Total Elements: {}", self.total_elements())?;
        writeln!(f, "  Has Temperatures: {}", self.has_temperatures())?;
        writeln!(f, "  Has Velocities: {}", self.has_velocities())?;
        writeln!(f, "  Has Accelerations: {}", self.has_accelerations())?;
        writeln!(f, "  64-bit IDs: {}", self.has_64bit_ids)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_creation() {
        let header = Header::new();
        assert_eq!(header.numnp(), 0);
        assert_eq!(header.nel8(), 0);
        assert_eq!(header.nel4(), 0);
    }

    #[test]
    fn test_header_setters() {
        let mut header = Header::new();
        header.set_numnp(100);
        header.set_nel8(50);
        header.set_nel4(75);

        assert_eq!(header.numnp(), 100);
        assert_eq!(header.nel8(), 50);
        assert_eq!(header.nel4(), 75);
    }

    #[test]
    fn test_header_validation() {
        let mut header = Header::new();
        header.set_numnp(100);
        header.set_ndim(3);
        assert!(header.validate().is_ok());

        header.set_numnp(-1);
        assert!(header.validate().is_err());
    }

    #[test]
    fn test_total_elements() {
        let mut header = Header::new();
        header.set_nel8(10);
        header.set_nel4(20);
        header.set_nel2(5);
        header.set_nelth(3);

        assert_eq!(header.total_elements(), 38);
    }
}
