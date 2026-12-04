//! Commands for real radios: device listing, PTT test, tone, monitor, decode, modem.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use vardefm_audio::{open_input, open_output, Channel, RATE};
use vardefm_modem::{Modem, OfdmParams, Receiver, RxBurst, LEVELS};
use vardefm_ptt::PttSpec;
use vardefm_tnc::level::{meter_line, LevelMeter, Verdict};

type Res = Result<(), String>;

fn e(x: impl std::fmt::Display) -> String {
    x.to_string()
}

/// Ctrl-C sets the returned flag, so loops can stop and release PTT. On Linux and macOS
/// SIGTERM sets it too: that is what `systemctl stop`, `kill` and a system shutdown send.
/// On Windows closing the console window sets it too, and the process is kept alive until
/// PTT is released (see `console_close`).
///
/// SIGHUP (the terminal or SSH session closed) is left alone, so a modem started with
/// `nohup` keeps running.
pub fn stop_flag() -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    let _ = ctrlc::set_handler(move || s.store(true, Ordering::Relaxed));
    #[cfg(unix)]
    let _ = signal_hook::flag::register(signal_hook::consts::SIGTERM, stop.clone());
    // After ctrlc's handler: Windows calls the last registered handler first.
    #[cfg(windows)]
    console_close::install(stop.clone());
    stop
}

/// Windows ends a console process as soon as its console control handler returns from a
/// close event (console window or Windows Terminal tab closed, logoff, shutdown), or after
/// about 5 s if it doesn't return. ctrlc's handler returns at once, so the process used to
/// be killed before the main loop saw the stop flag: PTT stayed keyed (a CM108/AIOC GPIO
/// stays set until written again).
///
/// This handler runs before ctrlc's. For a close event it sets the stop flag and then holds
/// the process for up to [`console_close::GRACE`]: the command releases PTT and returns, and
/// returning from `main` ends the process, this waiting thread with it. Ctrl-C and
/// Ctrl-Break are passed on to ctrlc unchanged.
///
/// Logoff and shutdown are best effort: Windows doesn't send them to a console process that
/// has loaded user32.dll, which opening audio (COM) does. Ending the process from Task Manager or
/// `taskkill /F` can't be caught at all.
#[cfg(windows)]
mod console_close {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, OnceLock};
    use std::time::Duration;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{FALSE, TRUE};
    use windows_sys::Win32::System::Console::{
        SetConsoleCtrlHandler, CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT,
    };

    /// How long a close event may hold off the end of the process; Windows allows about 5 s.
    pub const GRACE: Duration = Duration::from_secs(4);

    static STOP: OnceLock<Arc<AtomicBool>> = OnceLock::new();

    /// Registers the handler once; later calls do nothing, like `ctrlc::set_handler`.
    pub fn install(stop: Arc<AtomicBool>) {
        if STOP.set(stop).is_ok() {
            // SAFETY: `handler` is a plain function that lives as long as the process.
            unsafe { SetConsoleCtrlHandler(Some(handler), TRUE) };
        }
    }

    unsafe extern "system" fn handler(event: u32) -> BOOL {
        match event {
            CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT => {
                if let Some(stop) = STOP.get() {
                    stop.store(true, Ordering::Relaxed);
                }
                std::thread::sleep(GRACE);
                TRUE
            }
            _ => FALSE,
        }
    }
}

pub fn devices() -> Res {
    let (ins, outs) = vardefm_audio::list_devices().map_err(e)?;
    println!("Audio input devices (--audio-in, any unique part of the name):");
    for d in ins {
        println!("  {d}");
    }
    println!("Audio output devices (--audio-out):");
    for d in outs {
        println!("  {d}");
    }
    println!("CM108/CM119-type PTT devices (--ptt cm108[:<gpio>][@<path>]):");
    match vardefm_ptt::find_cm108() {
        Ok(v) if v.is_empty() => println!("  none found"),
        Ok(v) => {
            for d in v {
                println!("  {:04x}:{:04x} {} {}  path: {}", d.vid, d.pid, d.manufacturer, d.product, d.path);
            }
        }
        Err(err) => println!("  cannot list HID devices: {err}"),
    }
    if cfg!(target_os = "linux") {
        println!("GPIO pins: --ptt gpio:<n> keys BCM pin GPIO<n> (e.g. gpio:17 = Raspberry Pi header pin 11)");
    }
    println!("Serial ports (--ptt rts:<port> or dtr:<port>):");
    let ports = vardefm_ptt::serial_ports();
    if ports.is_empty() {
        println!("  none found");
    }
    for p in ports {
        println!("  {p}");
    }
    Ok(())
}

pub fn ptt_test(spec: &str, seconds: f32) -> Res {
    let spec: PttSpec = spec.parse()?;
    if spec == PttSpec::None {
        return Err("with --ptt vox nothing is keyed by VardeFM: the interface keys the radio when it hears \
                    audio. Test it with `vardefm tone --audio-out <device> --seconds 2`."
            .into());
    }
    let stop = stop_flag();
    let mut ptt = vardefm_ptt::open(&spec).map_err(e)?;
    println!("Keying {} for {seconds} s (Ctrl-C to stop early)...", ptt.describe());
    ptt.set(true).map_err(e)?;
    let start = Instant::now();
    while start.elapsed().as_secs_f32() < seconds && !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(20));
    }
    ptt.set(false).map_err(e)?;
    println!("Released.");
    Ok(())
}

pub fn tone(audio_out: Option<&str>, channel: Channel, spec: &str, freq: f32, level: f32, seconds: f32) -> Res {
    let spec: PttSpec = spec.parse()?;
    let stop = stop_flag();
    let mut ptt = vardefm_ptt::open(&spec).map_err(e)?;
    let mut out = open_output(audio_out, channel).map_err(e)?;
    println!(
        "Tone {freq} Hz at {:.1} dBFS on '{}' for {seconds} s, PTT {}",
        20.0 * level.log10(),
        out.name,
        ptt.describe()
    );
    println!("Set the sound card or radio level so this tone gives full FM deviation:");
    println!("about 2.5 kHz on the mic input (narrow) or 3 kHz on the data port (wide).");
    let n = (seconds * RATE as f32) as usize;
    let audio: Vec<f32> =
        (0..n).map(|i| level * (2.0 * std::f32::consts::PI * freq * i as f32 / RATE as f32).sin()).collect();
    ptt.set(true).map_err(e)?;
    let end = out.play(&audio);
    while out.consumed() < end && !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(20));
    }
    out.flush();
    std::thread::sleep(Duration::from_millis(50));
    ptt.set(false).map_err(e)?;
    println!("Done.");
    Ok(())
}

fn print_burst(t: f64, b: &RxBurst) {
    let h = b.header;
    let ok = b.payload.iter().filter(|p| p.is_some()).count();
    let level = if h.ncw > 0 { LEVELS[h.level as usize].name } else { "-" };
    println!(
        "{t:8.2}s burst {:<10} session {:02x} {:<9} cw {ok}/{}  SNR {:.1} dB  peak {:.1} dBFS ({})",
        format!("{:?}", h.kind),
        h.session,
        level,
        h.ncw,
        b.snr_db,
        b.level.peak_dbfs,
        Verdict::of(b.level).advice()
    );
}

pub fn monitor(audio_in: Option<&str>, channel: Channel, mode: &str) -> Res {
    let params = OfdmParams::by_name(mode).ok_or("mode must be narrow or wide")?;
    let modem = Arc::new(Modem::new(params, 0.1));
    let mut rx = Receiver::new(modem);
    let input = open_input(audio_in, channel).map_err(e)?;
    let stop = stop_flag();
    println!("Listening on '{}' ({} Hz). Ctrl-C to stop.", input.name, input.device_rate);
    println!("Aim for received modem audio peaks around -6 dBFS, never at 0 dBFS (clipping).");
    let mut meter = LevelMeter::new(RATE as usize / 2);
    let mut pos = 0u64;
    while !stop.load(Ordering::Relaxed) {
        let Ok(chunk) = input.rx.recv_timeout(Duration::from_millis(200)) else { continue };
        pos += chunk.len() as u64;
        for b in rx.push(&chunk) {
            print_burst(pos as f64 / RATE as f64, &b);
        }
        if let Some(level) = meter.push(&chunk) {
            println!("{:8.2}s {}", pos as f64 / RATE as f64, meter_line(level));
        }
    }
    Ok(())
}

pub fn decode(path: &str, mode: &str) -> Res {
    let params = OfdmParams::by_name(mode).ok_or("mode must be narrow or wide")?;
    let (fs, samples) = vardefm_cli::read_wav(path).map_err(e)?;
    if fs != RATE {
        return Err(format!("{path} is {fs} Hz; it must be 48000 Hz"));
    }
    let mut rx = Receiver::new(Arc::new(Modem::new(params, 0.1)));
    let mut count = 0;
    for chunk in samples.chunks(480).chain(std::iter::once(&vec![0.0; RATE as usize][..])) {
        for b in rx.push(chunk) {
            print_burst(b.end_sample as f64 / RATE as f64, &b);
            count += 1;
        }
    }
    println!("{count} bursts decoded");
    Ok(())
}
