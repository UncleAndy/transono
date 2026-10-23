use crate::core::error::{CoreError, Result};
use crate::ctl::backend::{Backend, DeviceSet, DeviceStatus, DoctorReport};

/// Backend implementation for Windows.
///
/// A virtual audio device on Windows is a third-party driver (VB-Cable,
/// VoiceMeeter) that transono does not manage yet, so every operation reports
/// this honestly instead of pretending to work. Creating the backend itself
/// succeeds: the rest of the library — capture, playback, providers — works
/// through WASAPI and does not need it.
pub struct WindowsBackend;

impl WindowsBackend {
    /// Creates the backend. Nothing to initialise while devices are unmanaged.
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    fn unsupported() -> CoreError {
        CoreError::Internal("virtual audio devices are not supported on Windows yet".to_string())
    }
}

impl Backend for WindowsBackend {
    fn init(&self, _lang: &str) -> Result<()> {
        Err(Self::unsupported())
    }

    fn remove(&self, _lang: &str) -> Result<()> {
        Err(Self::unsupported())
    }

    fn devices(&self, _lang: &str) -> Result<DeviceSet> {
        Err(Self::unsupported())
    }

    fn status(&self, _lang: &str) -> Result<Vec<DeviceStatus>> {
        Err(Self::unsupported())
    }

    fn doctor(&self) -> Result<DoctorReport> {
        Err(Self::unsupported())
    }
}
