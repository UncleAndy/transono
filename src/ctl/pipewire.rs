use cpal::traits::{DeviceTrait, HostTrait};
use std::num::ParseIntError;
use std::process::Command;

use crate::core::error::{CoreError, Result};
use crate::ctl::backend::{Backend, DeviceSet, DeviceState, DeviceStatus, DoctorReport};

/// Backend implementation for PipeWire.
pub struct PipewireBackend;

impl PipewireBackend {
    /// Creates a new PipeWire backend.
    pub fn new() -> Result<PipewireBackend> {
        Ok(Self {})
    }
}

impl Backend for PipewireBackend {
    fn init(&self, lang: &str) -> Result<()> {
        let status = self.status(lang)?;

        let present = status
            .iter()
            .filter(|s| matches!(s.state, DeviceState::Present))
            .count();

        match present {
            4 => return Ok(()),

            0 => {
                let devices = VirtualAudioDevices::create(lang)?;
                std::mem::forget(devices);
                Ok(())
            }

            _ => {
                VirtualAudioDevices::cleanup(Some(lang))?;

                let devices = VirtualAudioDevices::create(lang)?;
                std::mem::forget(devices);

                Ok(())
            }
        }
    }

    fn remove(&self, lang: &str) -> Result<()> {
        VirtualAudioDevices::cleanup(Some(lang))
    }

    fn devices(&self, lang: &str) -> Result<DeviceSet> {
        Ok(VirtualAudioDevices::names(lang))
    }

    fn status(&self, lang: &str) -> Result<Vec<DeviceStatus>> {
        let host = cpal::host_from_id(cpal::HostId::PipeWire)
            .map_err(|e| CoreError::Cpal(e.to_string()))?;

        let inputs = host
            .input_devices()
            .map_err(|e| CoreError::Internal(e.to_string()))?
            .collect::<Vec<_>>();

        let outputs = host
            .output_devices()
            .map_err(|e| CoreError::Internal(e.to_string()))?
            .collect::<Vec<_>>();

        let mut result = Vec::new();

        // Пока проверяем только один язык.
        // Позже это можно будет заменить на чтение State.
        let devices = VirtualAudioDevices::names(lang);

        result.push(DeviceStatus {
            name: devices.to_meeting_microphone_in.clone(),
            state: if has_device(inputs.iter().cloned(), &devices.to_meeting_microphone_in) {
                DeviceState::Present
            } else {
                DeviceState::Missing
            },
        });

        result.push(DeviceStatus {
            name: devices.from_meeting_speaker_out.clone(),
            state: if has_device(outputs.iter().cloned(), &devices.from_meeting_speaker_out) {
                DeviceState::Present
            } else {
                DeviceState::Missing
            },
        });

        result.push(DeviceStatus {
            name: devices.internal_from_meeting_microphone_in.clone(),
            state: if has_device(
                inputs.iter().cloned(),
                &devices.internal_from_meeting_microphone_in,
            ) {
                DeviceState::Present
            } else {
                DeviceState::Missing
            },
        });

        result.push(DeviceStatus {
            name: devices.internal_to_meeting_speaker_out.clone(),
            state: if has_device(
                outputs.iter().cloned(),
                &devices.internal_to_meeting_speaker_out,
            ) {
                DeviceState::Present
            } else {
                DeviceState::Missing
            },
        });

        Ok(result)
    }

    fn doctor(&self) -> Result<DoctorReport> {
        todo!()
    }
}

/// Collection of virtual audio devices for a specific session.
#[derive(Clone)]
pub struct VirtualAudioDevices {
    /// Device pair for audio coming from the session.
    pub from: VirtualAudioDevicePair,
    /// Device pair for audio going to the session.
    pub to: VirtualAudioDevicePair,
}

/// A pair of virtual audio devices (sink and source).
#[derive(Clone)]
pub struct VirtualAudioDevicePair {
    /// Name of the PulseAudio/PipeWire sink.
    pub sink_name: String,
    /// Name of the PulseAudio/PipeWire source.
    pub source_name: String,

    /// Human-readable name for output.
    pub output_name: String,
    /// Human-readable name for input.
    pub input_name: String,
}

impl VirtualAudioDevices {
    /// Creates a new set of virtual audio devices for the specified language.
    ///
    /// This returns a set containing:
    /// - VirtualAudioDevices object to manage their lifetime
    /// - Device names for playback and capture
    pub fn create(lang: &str) -> Result<Self> {
        let to_pair = create_pair(lang, "ToMeeting", HiddenDevice::Output)?;
        let from_pair = create_pair(lang, "FromMeeting", HiddenDevice::Input)?;
        Ok(Self {
            to: to_pair.clone(),
            from: from_pair.clone(),
        })
    }

    /// Returns the names of virtual devices for a specific language.
    pub fn names(lang: &str) -> DeviceSet {
        let lang = lang.to_uppercase();

        DeviceSet {
            to_meeting_microphone_in: format!("Translator.{lang}.ToMeeting.Microphone"),

            internal_to_meeting_speaker_out: format!("___internal.not_use.{lang}_out"),

            from_meeting_speaker_out: format!("Translator.{lang}.FromMeeting.Speaker"),

            internal_from_meeting_microphone_in: format!("___internal.not_use.{lang}_in"),
        }
    }

    /// Cleans up virtual devices, optionally filtered by language.
    pub fn cleanup(lang: Option<&str>) -> Result<()> {
        let output = Command::new("pactl")
            .args(["list", "short", "modules"])
            .output();

        if !output.is_ok() {
            return Err(CoreError::Internal(
                "failed to execute 'pactl list short modules'".to_string(),
            ));
        };

        let stdout = String::from_utf8(output.unwrap().stdout);
        let stdout = match stdout {
            Ok(stdout) => stdout,
            Err(e) => return Err(CoreError::Internal(e.to_string())),
        };

        // Сначала собираем id, потом удаляем.
        // Это безопаснее, если список модулей во время удаления изменится.
        let mut modules = Vec::<u32>::new();

        let prefix;
        let public;

        match lang {
            Some(lang) => {
                prefix = format!("translator_{lang}");
                public = format!("Translator.{}", lang.to_uppercase());
            }
            None => {
                prefix = "translator_".to_owned();
                public = "Translator.".to_owned();
            }
        }

        for line in stdout.lines() {
            if !(line.contains(&prefix) || line.contains(&public)) {
                continue;
            }

            let Some(id) = line.split_whitespace().next() else {
                continue;
            };

            if let Ok(id) = id.parse::<u32>() {
                modules.push(id);
            }
        }

        // Лучше удалять в обратном порядке:
        // сначала remap-source, потом null-sink.
        modules.sort_unstable_by(|a, b| b.cmp(a));

        for id in modules {
            let status = Command::new("pactl")
                .args(["unload-module", &id.to_string()])
                .status()
                .map_err(|e| CoreError::Internal(e.to_string()))?;

            if !status.success() {
                eprintln!("Failed to unload PulseAudio module {}", id);
            }
        }

        Ok(())
    }

    /// Returns the device set for this instance.
    pub fn device_set(&self) -> DeviceSet {
        DeviceSet {
            to_meeting_microphone_in: self.to.input_name.clone(),

            from_meeting_speaker_out: self.from.output_name.clone(),

            internal_to_meeting_speaker_out: self.to.output_name.clone(),

            internal_from_meeting_microphone_in: self.from.input_name.clone(),
        }
    }
}

enum HiddenDevice {
    Input,
    Output,
}

fn create_pair(
    lang: &str,
    prefix: &str,
    hide_device: HiddenDevice,
) -> Result<VirtualAudioDevicePair> {
    let lang = lang.to_lowercase();

    let sink_name = format!("translator_{lang}_{prefix}_speaker");
    let source_name = format!("translator_{lang}_{prefix}_microphone");

    let names = VirtualAudioDevices::names(lang.as_str());

    let output_name = match hide_device {
        HiddenDevice::Output => {
            // format!("___internal.not_use.{}", lang.to_uppercase())
            names.internal_to_meeting_speaker_out
        }
        HiddenDevice::Input => {
            // format!("Translator.{}.{}.Speaker", lang.to_uppercase(), prefix)
            names.to_meeting_microphone_in
        }
    };
    let sink_properties = &format!("device.description={output_name}");
    let _ = load_module(
        "module-null-sink",
        &[
            ("sink_name", &sink_name),
            ("sink_properties", sink_properties),
        ],
    )?;

    let input_name = match hide_device {
        HiddenDevice::Output => {
            // format!("Translator.{}.{}.Microphone", lang.to_uppercase(), prefix)
            names.from_meeting_speaker_out
        }
        HiddenDevice::Input => {
            // format!("___internal.not_use.{}_", lang.to_uppercase())
            names.internal_from_meeting_microphone_in
        }
    };
    let sink_properties = &format!("device.description={input_name}");
    let _ = load_module(
        "module-remap-source",
        &[
            ("master", &format!("{sink_name}.monitor")),
            ("source_name", &source_name),
            ("source_properties", sink_properties),
        ],
    )?;

    Ok(VirtualAudioDevicePair {
        sink_name,
        source_name,
        output_name,
        input_name,
    })
}

fn load_module(module: &str, args: &[(&str, &str)]) -> Result<u32> {
    let mut cmd = Command::new("pactl");

    cmd.arg("load-module");
    cmd.arg(module);

    for (k, v) in args {
        cmd.arg(format!("{k}={v}"));
    }

    let out = cmd
        .output()
        .map_err(|e| CoreError::Internal(e.to_string()))?;

    if !out.status.success() {
        return Err(CoreError::Internal(format!(
            "{}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }

    let res = String::from_utf8(out.stdout)
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .trim()
        .parse()
        .map_err(|e: ParseIntError| CoreError::Internal(e.to_string()))?;

    Ok(res)
}

#[allow(unused)]
fn unload_module(id: u32) -> Result<()> {
    let status = Command::new("pactl")
        .args(["unload-module", &id.to_string()])
        .status()
        .map_err(|e| CoreError::Internal(e.to_string()))?;

    if !status.success() {
        return Err(CoreError::Internal(
            "pactl unload-module failed".to_string(),
        ));
    }

    Ok(())
}

fn has_device<I>(devices: I, name: &str) -> bool
where
    I: IntoIterator<Item = cpal::Device>,
{
    devices.into_iter().any(|d| {
        d.description()
            .map(|d| d.to_string() == name)
            .unwrap_or(false)
    })
}
