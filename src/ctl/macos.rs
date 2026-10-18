use crate::core::error::{CoreError, Result};
use crate::ctl::backend::{Backend, DeviceSet, DeviceStatus, DoctorReport};

/// Backend implementation for macOS.
///
/// Virtual audio devices on macOS are third-party drivers (BlackHole,
/// Loopback) that transono does not manage yet, so every operation reports
/// this honestly instead of pretending to work.
pub struct MacosBackend;

impl MacosBackend {
    /// Creates the backend. Nothing to initialise while devices are unmanaged.
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    fn unsupported() -> CoreError {
        CoreError::Internal("virtual audio devices are not supported on macOS yet".to_string())
    }
}

impl Backend for MacosBackend {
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
