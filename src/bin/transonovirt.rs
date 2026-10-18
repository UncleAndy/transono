use std::process;

#[cfg(target_os = "linux")]
use anyhow::{anyhow, Result};
#[cfg(target_os = "linux")]
use clap::Parser;
#[cfg(target_os = "linux")]
use daemonize::Daemonize;
#[cfg(target_os = "linux")]
use pipewire::context::ContextRc;
#[cfg(target_os = "linux")]
use pipewire::main_loop::MainLoopRc;
#[cfg(target_os = "linux")]
use std::ffi::CString;
#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::io::Read;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use transono::ctl::pipewire::VirtualAudioDevices;

/// `transonovirt` drives PipeWire virtual audio devices, which exist on Linux
/// only. On other platforms the binary says so instead of quietly doing nothing:
/// a binary that silently succeeds without managing a device is worse than a
/// missing one.
#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("transonovirt manages PipeWire virtual audio devices and exists on Linux only");
    process::exit(1);
}

#[cfg(target_os = "linux")]
#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    /// Language code or 'remove' command
    action: String,
    /// Language code if first argument is 'remove'
    language: Option<String>,
}

#[cfg(target_os = "linux")]
fn get_cache_dir() -> PathBuf {
    let mut path = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    path.push("transonovirt");
    let _ = fs::create_dir_all(&path).expect("Не удалось создать директорию кэша");
    path
}

#[cfg(target_os = "linux")]
fn get_pid_file(language: &str) -> PathBuf {
    let mut path = get_cache_dir();
    path.push(format!("{}.pid", language));
    path
}

#[cfg(target_os = "linux")]
fn get_log_file(language: &str) -> PathBuf {
    let mut path = get_cache_dir();
    path.push(format!("{}.log", language));
    path
}

#[cfg(target_os = "linux")]
fn main() -> Result<()> {
    let cli = Cli::parse();

    let (language, is_stop) = match cli.action.as_str() {
        "remove" | "stop" => {
            if let Some(lang) = cli.language {
                (lang, true)
            } else {
                return Err(anyhow!("Укажите язык: transonovirt {} <lang>", cli.action));
            }
        }
        "start" => {
            if let Some(lang) = cli.language {
                (lang, false)
            } else {
                return Err(anyhow!("Укажите язык для запуска: transonovirt start <lang>"));
            }
        }
        lang => (lang.to_string(), false),
    };

    if is_stop {
        let pid_file = get_pid_file(&language);
        if !pid_file.exists() {
            println!("Устройства для языка {} не найдены", language);
            return Ok(());
        }

        let mut file = fs::File::open(&pid_file)?;
        let mut pid_str = String::new();
        file.read_to_string(&mut pid_str)?;
        if let Ok(pid) = pid_str.trim().parse::<i32>() {
            // Kill process
            let _ = process::Command::new("kill").arg(pid.to_string()).status();
            println!("Остановка устройств для языка {} (PID: {})", language, pid);
        }
        let _ = fs::remove_file(&pid_file);
        return Ok(());
    }

    // Start logic
    let pid_file = get_pid_file(&language);
    let log_file = get_log_file(&language);

    if pid_file.exists() {
        let mut file = fs::File::open(&pid_file)?;
        let mut pid_str = String::new();
        file.read_to_string(&mut pid_str)?;
        if let Ok(pid) = pid_str.trim().parse::<i32>() {
            // Check if process exists
            if let Ok(process) = process::Command::new("ps").arg("-p").arg(pid.to_string()).output() {
                if process.status.success() {
                    println!("Виртуальные устройства для языка {} уже запущены (PID: {})", language, pid);
                    return Ok(());
                }
            }
        }
        // Stale pid file
        let _ = fs::remove_file(&pid_file);
    }

    println!("Запуск виртуальных устройств для языка: {}", language);

    let stdout = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)?;
    let stderr = stdout.try_clone()?;

    let daemonize = Daemonize::new()
        .pid_file(&pid_file)
        .chown_pid_file(false) // We don't need root
        .stdout(stdout)
        .stderr(stderr)
        .umask(0o027);

    if let Err(e) = daemonize.start() {
        return Err(anyhow!("Ошибка при переходе в режим демона: {}", e));
    }

    // From here on we are in the background (child process)
    let names = VirtualAudioDevices::names(&language);

            pipewire::init();
            let main_loop = MainLoopRc::new(None).map_err(|e| anyhow!("Не удалось создать Main Loop: {}", e))?;
            let context = ContextRc::new(&main_loop, None).map_err(|e| anyhow!("Не удалось создать Context: {}", e))?;
            let _core = context.connect_rc(None).map_err(|e| anyhow!("Не удалось подключиться к Core: {}", e))?;

            let dev1_args = format!("\
                node.passive = true \
                capture.props = {{ \
                    node.name = \"{}\" \
                    node.description = \"{}\" \
                    media.class = \"Audio/Sink\" \
                    node.target = \"{}\" \
                    node.passive = true \
                    audio.format = \"F32\" \
                    audio.rate = 48000 \
                    audio.position = \"FL,FR\" \
                }} \
                playback.props = {{ \
                    node.name = \"{}\" \
                    node.description = \"{}\" \
                    media.class = \"Audio/Source\" \
                    node.source = \"{}\" \
                    node.passive = true \
                    audio.format = \"F32\" \
                    audio.rate = 48000 \
                    audio.position = \"FL,FR\" \
                }}",
                names.from_meeting_speaker_out,
                names.from_meeting_speaker_out,
                names.internal_from_meeting_microphone_in,
                names.internal_from_meeting_microphone_in,
                names.internal_from_meeting_microphone_in,
                names.from_meeting_speaker_out,
            );

            let dev2_args = format!("\
                capture.props = {{ \
                    node.name = \"{}\" \
                    node.description = \"{}\" \
                    media.class = \"Audio/Sink\" \
                    node.passive = true \
                    node.always-process = true \
                    node.dont-reconnect = true \
                    target.delay-connect = true \
                    node.autoconnect = false \
                    audio.format = \"F32\" \
                    audio.rate = 48000 \
                    audio.position = \"FL,FR\" \
                }} \
                playback.props = {{ \
                    node.name = \"{}\" \
                    node.description = \"{}\" \
                    media.class = \"Audio/Source\" \
                    node.virtual = true \
                    node.autoconnect = false \
                    audio.format = \"F32\" \
                    audio.rate = 48000 \
                    audio.position = \"FL,FR\" \
                }}",
                names.internal_to_meeting_speaker_out,
                names.internal_to_meeting_speaker_out,
                names.to_meeting_microphone_in,
                names.to_meeting_microphone_in,
            );

            let _dev1_module = unsafe {
                let name = CString::new("libpipewire-module-loopback").unwrap();
                let args = CString::new(dev1_args).unwrap();
                pipewire::sys::pw_context_load_module(
                    context.as_raw_ptr(),
                    name.as_ptr(),
                    args.as_ptr(),
                    std::ptr::null_mut(),
                )
            };
            if _dev1_module.is_null() {
                return Err(anyhow!("Не удалось создать Устройство 1"));
            }

            let _dev2_module = unsafe {
                let name = CString::new("libpipewire-module-loopback").unwrap();
                let args = CString::new(dev2_args).unwrap();
                pipewire::sys::pw_context_load_module(
                    context.as_raw_ptr(),
                    name.as_ptr(),
                    args.as_ptr(),
                    std::ptr::null_mut(),
                )
            };
            if _dev2_module.is_null() {
                return Err(anyhow!("Не удалось создать Устройство 2"));
            }

            // Running main loop will block until process exits
            main_loop.run();

            Ok(())
}
