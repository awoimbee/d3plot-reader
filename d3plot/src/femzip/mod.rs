//! Femzip module for reading compressed d3plot files
//!
//! This module provides support for reading femzip-compressed d3plot files (`.fz` extension).
//! Femzip is a proprietary compression format that requires native libraries to decompress.
//!
//! # Features
//!
//! - Detect femzip files
//! - Read compressed geometry and state data
//! - Interface with native femzip libraries via FFI
//!
//! # Note
//!
//! This module requires the femzip native libraries to be available at runtime.
//! The libraries are typically provided by SIDACT/femzip and include:
//! - `libfemzip_a_dyna_sidact_generic.so` (Linux) or `.dll` (Windows)
//! - `api_extended.so` (Linux) or `.dll` (Windows)
//! - Additional dependencies (Intel libraries, etc.)

use std::path::Path;

pub mod api;
pub mod reader;
pub mod types;

pub use api::FemzipAPI;
pub use reader::FemzipReader;
pub use types::*;

/// Check if a file is a femzip file by inspecting its header
///
/// This is a simple check that looks for femzip magic bytes without
/// requiring the native libraries to be loaded.
pub fn is_femzip_file<P: AsRef<Path>>(path: P) -> bool {
    use std::fs::File;
    use std::io::Read;

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };

    // Read first 256 bytes to check for femzip signature
    let mut buffer = vec![0u8; 256];
    if file.read(&mut buffer).is_err() {
        return false;
    }

    // Check for femzip signature patterns
    // Femzip files typically have specific markers in the header
    // Looking for "U$BV" signature at offset 0x28 (as seen in hexdump)
    if buffer.len() >= 0x2c {
        if &buffer[0x28..0x2c] == b"U$BV" {
            return true;
        }
    }

    // Alternative check: look for compression markers
    // Femzip files often contain "femzip" string or specific version markers
    let buffer_str = String::from_utf8_lossy(&buffer);
    if buffer_str.contains("femzip") || buffer_str.contains("FEMZIP") {
        return true;
    }

    false
}

/// Femzip variable category enumeration
///
/// Represents the different types of variables that can be stored in femzip files
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FemzipVariableCategory {
    /// Geometry data
    Geometry = -5,
    /// Part data
    Part = -2,
    /// Global variables
    Global = -1,
    /// Node data
    Node = 0,
    /// Solid element data
    Solid = 1,
    /// Thick shell element data
    ThickShell = 2,
    /// Beam element data
    Beam = 3,
    /// Tool element data
    Tools = 4,
    /// Shell element data
    Shell = 5,
    /// SPH particle data
    Sph = 6,
    /// FPM data
    Fpm = 7,
    /// CFD data
    Cfd = 8,
    /// CPM float variables
    CpmFloatVar = 9,
    /// CPM airbag data
    CpmAirbag = 10,
    /// CPM integer variables
    CpmIntVar = 11,
    /// Radioss state data
    RadiossStateData = 12,
    /// 20-node hexahedral elements
    Hexa20 = 13,
}

impl FemzipVariableCategory {
    /// Convert from integer value
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            -5 => Some(Self::Geometry),
            -2 => Some(Self::Part),
            -1 => Some(Self::Global),
            0 => Some(Self::Node),
            1 => Some(Self::Solid),
            2 => Some(Self::ThickShell),
            3 => Some(Self::Beam),
            4 => Some(Self::Tools),
            5 => Some(Self::Shell),
            6 => Some(Self::Sph),
            7 => Some(Self::Fpm),
            8 => Some(Self::Cfd),
            9 => Some(Self::CpmFloatVar),
            10 => Some(Self::CpmAirbag),
            11 => Some(Self::CpmIntVar),
            12 => Some(Self::RadiossStateData),
            13 => Some(Self::Hexa20),
            _ => None,
        }
    }

    /// Convert to integer value
    pub fn to_i32(self) -> i32 {
        self as i32
    }
}

/// Femzip array type enumeration
///
/// Identifies specific variable types within categories
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FemzipArrayType {
    // Global
    GlobalData,

    // Part results
    PartResults,

    // Node variables
    NodeDisplacement,
    NodeTemperatures,
    NodeAccelerations,
    NodeHeatFlux,
    NodeMassScaling,
    NodeTemperatureGradient,
    NodeVelocities,

    // Beam variables
    BeamSShearResultant,
    BeamTShearResultant,
    BeamSBendingMoment,
    BeamTBendingMoment,
    BeamAxialForce,
    BeamTorsionalMoment,
    BeamAxialStress,
    BeamShearStressRS,
    BeamShearStressTR,
    BeamPlasticStrain,
    BeamAxialStrain,

    // Airbag variables
    AirbagStateGeom,
    AirbagParticlePosX,
    AirbagParticlePosY,
    AirbagParticlePosZ,
    AirbagParticleVelX,
    AirbagParticleVelY,
    AirbagParticleVelZ,
    AirbagParticleMass,
    AirbagParticleRadius,
    AirbagParticleSpinEnergy,
    AirbagParticleTranEnergy,
    AirbagParticleNeighborDist,
    AirbagParticleGasChamberID,
    AirbagParticleChamberID,
    AirbagParticleLeakage,

    // Stress/Strain variables
    StressX,
    StressY,
    StressZ,
    StressXY,
    StressYZ,
    StressXZ,
    EffectivePlasticStrain,
    HistoryVars,
    BendingMomentMx,
    BendingMomentMy,
    BendingMomentMxy,
    ShearForceX,
    ShearForceY,
    NormalForceX,
    NormalForceY,
    NormalForceXY,
    Thickness,
    Unknown1,
    Unknown2,
    StrainInnerX,
    StrainInnerY,
    StrainInnerZ,
    StrainInnerXY,
    StrainInnerYZ,
    StrainInnerXZ,
    StrainOuterX,
    StrainOuterY,
    StrainOuterZ,
    StrainOuterXY,
    StrainOuterYZ,
    StrainOuterXZ,
    InternalEnergy,
    StrainX,
    StrainY,
    StrainZ,
    StrainXY,
    StrainYZ,
    StrainXZ,
}

impl FemzipArrayType {
    /// Try to parse from femzip variable name
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();

        if name.contains("global") {
            Some(Self::GlobalData)
        } else if name.contains("Parts: Energies and others") {
            Some(Self::PartResults)
        } else if name.contains("coordinates") {
            Some(Self::NodeDisplacement)
        } else if name.contains("temperatures") {
            Some(Self::NodeTemperatures)
        } else if name.contains("accelerations") {
            Some(Self::NodeAccelerations)
        } else if name.contains("heat_flux") {
            Some(Self::NodeHeatFlux)
        } else if name.contains("mass_scaling") {
            Some(Self::NodeMassScaling)
        } else if name.contains("dtdt") {
            Some(Self::NodeTemperatureGradient)
        } else if name.contains("velocities") {
            Some(Self::NodeVelocities)
        } else if name.contains("Sigma-x") {
            Some(Self::StressX)
        } else if name.contains("Sigma-y") {
            Some(Self::StressY)
        } else if name.contains("Sigma-z") {
            Some(Self::StressZ)
        } else if name.contains("Sigma-xy") {
            Some(Self::StressXY)
        } else if name.contains("Sigma-yz") {
            Some(Self::StressYZ)
        } else if name.contains("Sigma-zx") {
            Some(Self::StressXZ)
        } else if name.contains("Effective plastic strain") {
            Some(Self::EffectivePlasticStrain)
        } else if name.contains("thickness") {
            Some(Self::Thickness)
        } else if name.contains("internal_energy") {
            Some(Self::InternalEnergy)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_category_conversion() {
        assert_eq!(
            FemzipVariableCategory::from_i32(-5),
            Some(FemzipVariableCategory::Geometry)
        );
        assert_eq!(
            FemzipVariableCategory::from_i32(0),
            Some(FemzipVariableCategory::Node)
        );
        assert_eq!(
            FemzipVariableCategory::from_i32(5),
            Some(FemzipVariableCategory::Shell)
        );
        assert_eq!(FemzipVariableCategory::from_i32(999), None);
    }

    #[test]
    fn test_array_type_from_name() {
        assert_eq!(
            FemzipArrayType::from_name("coordinates"),
            Some(FemzipArrayType::NodeDisplacement)
        );
        assert_eq!(
            FemzipArrayType::from_name("Sigma-x"),
            Some(FemzipArrayType::StressX)
        );
    }
}
