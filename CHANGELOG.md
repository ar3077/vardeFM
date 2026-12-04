# Changelog

All notable changes to VardeFM. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Until 1.0 a minor version bump (0.x) means the on-air protocol changed: both stations must
run the same minor version.

## [Unreleased]

## [0.3.2-ortoo.6] - 2026-12-04

0.3.2-ortoo.5 with a receive fix for Unproto and a Windows build that needs no Visual C++
runtime; no upstream change since 0.3.2-ortoo.4. On the air this build is compatible with
0.3.2-ortoo.1 to .5 and with 0.3.x. Entries are upstream's, except those marked "(fork)".

### Fixed
- **A 0xFF byte cut Unproto bursts short (fork).** A receiver took any Unproto codeword
  whose 4th byte was 0xFF for a digipeater's void marker. The frame in it and every later
  frame of that burst were lost. A relayed broadcast through a last Via with SSID 15 can
  do this (its SSID byte with the H bit is 0xFF), and so can binary frames.
- **Closing the modem window releases PTT (fork, Windows).** Closing the console window
  (or Windows Terminal tab) during a burst ended VardeFM before it unkeyed, so a
  CM108/AIOC interface could stay keyed. It now stops and releases PTT first, as on
  Ctrl+C. Ending the process from Task Manager still can't be caught.

### Changed
- **Windows: no Visual C++ runtime needed (fork).** vardefm.exe has the C runtime built
  in, so it no longer needs vcruntime140.dll or the Visual C++ Redistributable.

## [0.3.2-ortoo.5] - 2026-11-27

0.3.2-ortoo.4 with upstream PR #80 (issue #58) cherry-picked, for an on-air test; no
other upstream change since 0.3.2-ortoo.4. On the air this build is compatible with
0.3.2-ortoo.1 to .4 and with 0.3.x. Entries are upstream's, except those marked "(fork)".

### Changed
- **A `CONNECT` right after ABORT waits.** It is accepted (`OK`) but starts only when
  the aborted session's `Disc` exchange ends, by the abort's deadline; a second
  `CONNECT` meanwhile gets `WRONG`. Before, it started at once. (#58)
- **Unproto waits for an aborted session's `Disc` exchange (fork).** A KISS frame
  written during a session goes out only once the `Disc` exchange after ABORT has
  ended, although the host gets DISCONNECTED at once.
- **Unproto and upstream #69 (fork, docs).** PROTOCOL.md 2.3 now notes that upstream
  stations with #69 hold the channel busy for a whole Unproto burst, while older ones
  drop it. This build drops kinds 6 and 7 as before.

### Fixed
- **ABORT's `Disc` could go into the peer's burst.** ABORT sent its one `Disc` at
  once, even while the peer was sending, and never again: if it was lost, the peer
  stayed in the session. The `Disc` now goes in our answer slot after the peer's next
  burst, or else on a clear channel, and is repeated like DISCONNECT's, up to 4 in all,
  until a `DiscAck`, up to a deadline from the ABORT (the busy timeout, or longer if
  the 4 `Disc`s need it). A called station that aborts before its `ConnectAck` went
  out sends none, and does not take the caller's retries of that call as a new call.
  DISCONNECTED is still reported at once, so the radio may key briefly after it. See
  section 3.3 of [docs/PROTOCOL.md](docs/PROTOCOL.md). On-air compatible. (#58)

## [0.3.2-ortoo.4] - 2026-11-23

Merged upstream master (29bcf4f). On the air this build is compatible with 0.3.2-ortoo.1
to .3 and with 0.3.x, with one caveat from upstream #51: a caller of this build connecting
to an older station gives up more often on a lossy channel, because the older station does
not resend its ConnectAck unless asked. The entries below are upstream's, as in its
changelog, except those marked "(fork)".

### Added
- **Embeddable engine and C ABI.** `vardefm-engine` holds the station and
  `RadioEngine` without sound-card, PTT-hardware or TCP dependencies.
  `vardefm-ffi` exposes a thread-free C API (`vfm_new`, `vfm_rx_audio`,
  `vfm_advance`, `vfm_tx_played`, host lines/data, optional TX/RX reports).
  Release builds include an Apple XCFramework (device, simulator, macOS). CI runs
  the C ABI tests under Miri. See [docs/EMBEDDING.md](docs/EMBEDDING.md).
- **`RadioEngine::advance`.** Advances the sample clock without feeding audio, so
  a host that gets no RX while keyed can still reach the PTT tail and watchdog.
- **Structured burst reports.** `RadioEngine::reports` carries per-burst TX/RX
  stats; log lines are formatted from the same values.

### Changed
- **`OfdmParams::detect_lowpass_hz` is now `detect_band_hz`**, a `(f32, Option<f32>)`:
  the high-pass corner and the optional low-pass corner, Hz. The high-pass cannot be
  turned off: library users who set `detect_lowpass_hz: Some(f)` now set
  `detect_band_hz: (lo, Some(f))` with the mode's corner (420 Hz narrow, 340 Hz wide). (#12)
- **`Ofdm::new` now panics on a cyclic prefix longer than 4/11 (0.36) of the FFT
  length**: detection's wider search for the second preamble (#61) does not cover a
  longer one. The built-in modes use 0.125.

- **The station now lives in `vardefm-engine` (fork).** Upstream moved it there (#46);
  the fork's additions moved with it. Unconnected broadcasts go through the engine as
  `HostIn::Kiss` and `HostOut::Kiss`; the KISS TCP port stays in `vardefm-tnc`. The C ABI
  has no KISS port: it cannot send Unproto frames and drops received ones (their
  `UNPROTO SN` lines still arrive), and a TX or RX report of an Unproto burst has `kind`
  5, for which there is no `VFM_KIND_` constant.

### Fixed
- A CTCSS tone in the received audio no longer hides bursts from detection. Detection
  now high-passes the audio (8th order, 420 Hz narrow, 340 Hz wide) and confirms
  preamble B on the high-passed audio. Before, a tone at the usual 750 Hz deviation hid
  every burst for 12 of the 21 EIA tones on the wide data port, and almost every burst
  in narrow mode on a radio whose de-emphasised audio output passes the sub-tone. In narrow mode the
  higher corner also detects weak bursts better. The tone still corrupts demodulation at
  the higher speed levels; that is not fixed here. (#12)
- **Wide mode missed bursts on audio that tilts down.** Since the CTCSS fix above,
  wide mode detected no burst on a clean signal, and missed most on a noisy one, when the
  receiving radio de-emphasises and the sender does not pre-emphasise, or when the
  sender's audio is tilted 6 dB/octave lower than the receiver expects. Detection
  looked for the second preamble too close to where its filtered audio put it. It now
  looks three times as far. In the simulator this also detects more weak bursts in
  both modes. (#61)
- **Session id clash, partly.** A caller no longer picks a session id it has heard on
  the channel in the last 10 minutes. With a shared id, a caller could take the Data of
  a session it overheard as its own answer, report CONNECTED to a station that never
  answered, and disturb that session (#27). A session the caller cannot hear can still
  share its id.
- **Connecting to a busy frequency.** A calling station took any Data burst with its
  session id as the answer to its request. When another session on the frequency used
  the same 1-byte id (1 call in 255), the caller reported CONNECTED, received that
  session's data and stalled it (#27). The caller now connects only on a ConnectAck
  naming its request. A called station that has not heard from the caller since its
  ConnectAck resends the ConnectAck, not Data, when a burst goes unanswered, so a lost
  ConnectAck no longer leaves the session half open. A called station also answers a
  repeated ConnectReq only from its own caller. Works with 0.3.x stations, but a caller
  of this version connecting to a 0.3.x station gives up more often on a lossy channel:
  0.3.x does not resend its ConnectAck unless asked, and its Data no longer stands in
  for it.
- A session whose peer went silent stayed connected forever if the channel then stayed
  busy (a stuck carrier, or other stations' traffic): retries, keepalives and a pending
  disconnect all wait for a free channel, so the retry limit was never reached. The
  same held for a connect request. The session (or connect attempt) now ends, and the
  host gets `DISCONNECTED`, once the channel has held back a burst we want to send for
  `LinkConfig::busy_timeout_s` (default 60 s) with none of our own bursts going out and
  nothing heard from the peer. A short quiet gap in the carrier, or a repeat sent as a
  digipeater, does not restart that time. A dropped session sends one Disc once the
  channel is quiet (if that comes within the same time again), so a peer that was there
  but could not be heard learns of it. A shorter setting is raised to a floor chosen to
  cover an exchange with the peer through the session's digipeaters, so the peer's own
  bursts and their repeats do not end a working session. (#32, #49)
- **PTT on SIGTERM.** On Linux and macOS, `modem`, `tone`, `ptt-test` and `monitor` now
  stop cleanly on SIGTERM (`systemctl stop`, `kill`, system shutdown) as they do on
  Ctrl-C, and release PTT. Before, a stop during a transmission could leave the radio
  keyed (#55).
- **`SN` for another caller's request (fork).** Since upstream #51 a called station
  ignores a repeated ConnectReq under its session id that names another caller or path,
  but the host still got an `SN` line with that burst's S/N. `SN` now reports only the
  session peer's bursts.

## [0.3.2-ortoo.3] - 2026-11-20

Merged upstream master (0061388).

### Changed
- Direct-link retries now give way to a busy channel (8945173): on-air timing change,
  still compatible with 0.3.x.
- One `BUFFER` report per write, not two (e76405b).
- Clearer refusal for a route with three digipeaters (ae029c9).
- Header-only SNR bounded from below (3587c20).
- **License.** VardeFM is now dual licensed under MIT OR Apache-2.0, at your option, so it
  can be embedded as a library in any application, including closed-source ones (#19). Releases up to and including
  0.3.2 remain available under GPL-3.0-or-later.
- The fork's own additions (Unproto/KISS, session SN, LEVELS) are now also MIT OR
  Apache-2.0; 0.3.2-ortoo.1 and .2 as released remain GPL-3.0-or-later.

## [0.3.2-ortoo.2] - 2026-11-19

Host-interface additions only: on the air this build is identical to 0.3.2-ortoo.1, with
the same compatibility.

### Added
- **Receive level reports (`LEVELS`, VardeFM only).** For a host's level meter: after
  `LEVELS ON` the modem sends `LEVEL <rms> <peak> <raw>` (dBFS, one decimal) on the
  command port about every 0.25 s while not transmitting, so a meter can follow the sound
  card's recording slider live. The measurement is the one `modem --levels` uses (no
  filtering, no AGC). `raw` is the peak before any input gain; today it always equals
  `peak`. After every decoded burst, of any kind, `RXPEAK <peak> <rms> 0` gives that
  burst's level (preamble to last data symbol), just before its `SN` / `UNPROTO SN` line,
  so the host can mark the last real signal apart from open-squelch hiss. Every
  `LEVELS ON` is also answered with one `RXPEAK` for the last burst decoded since the
  modem started, with its age in whole seconds. Off by default and off again when the
  command-port client disconnects; a host that never sends `LEVELS` sees no change. Real
  VARA answers `WRONG`. About 75 bytes a second while on. Details in docs/PROTOCOL.md §4.1
  and §4.2 ("Receive level").

### Changed
- The level meter (`modem --levels`, `monitor` and the new `LEVEL` reports) skips NaN
  and infinite samples from the sound card instead of showing NaN or inf.

## [0.3.2-ortoo.1] - 2026-11-16

This build is upstream 0.3.2 (digipeating included) plus unconnected broadcasts and S/N
reports for Ortoo. It is on-air compatible with 0.3.0, 0.3.1, 0.3.2 and 0.3.1-ortoo.x for
direct sessions, and with 0.3.2 for routed (digipeated) sessions. Older stations and stock
0.3.2 ignore the Unproto burst kind. Unproto bursts are never digipeated.

### Added
- **Unconnected broadcasts (Unproto) and a KISS port.** A new burst kind, 5 (`Unproto`),
  carries frames from a KISS-over-TCP port (default 8100, like VARA FM's;
  `modem --kiss-port <n|off>`) to every station that hears it. Each station delivers the
  frames to its own KISS clients byte for byte, KISS type byte included, so AX.25 UI
  frames work as on VARA FM: APRS, VarAC and Ortoo CQs (type 1, 7-character addresses)
  and broadcasts. Frames written within 0.3 s of each other share one burst, in order.
  Bursts use level 0, or level 1 for a frame too long for it, and go out only while there
  is no session, after the channel has been clear for 0.5–1 s. Unproto bursts are
  received in any state, including during a session. Stations older than this ignore
  kind 5 the way they ignore a corrupted header and report nothing. Their busy detection
  covers only about the first 1.7 s of such a burst, so in a longer burst an older
  station may start to transmit (PROTOCOL.md §2.3). `sim-pair` has `--a-kiss-port`/`--b-kiss-port` (defaults 8100/8110).
  Details in docs/PROTOCOL.md §2.3, §3.5 and §4.5.
- **S/N of received broadcasts (`UNPROTO SN`, VardeFM only).** After `UNPROTO SN ON`,
  each received Unproto burst gives one command-port line, `UNPROTO SN <dB> <crc> …`: the
  burst's S/N and the CRC-32 of each frame it delivered to the KISS port. A host matches
  KISS frames to the line by CRC, so the S/N reaches the right frames whatever order the
  two sockets deliver them in. The KISS port is unchanged: other KISS clients such as
  VarAC still get exactly the same bytes. Real VARA answers `WRONG` to `UNPROTO SN ON`.
  Details and the reasoning in docs/PROTOCOL.md §4.5.
- **`SN` reports, as VARA sends them.** After `CHAT ON`, the modem sends `SN <dB>` (one
  decimal, e.g. `SN 12.3`) on the command port after every burst it receives from its
  session peer. Bursts of other sessions on the frequency are not reported. The value is
  the receiver's pilot-based S/N of the demodulated audio, the same figure as in the
  modem's log. In `sim-pair` it reads within about 2.5 dB of the CNR above the FM
  threshold. `CHAT ON/OFF` used to be accepted and ignored. It now switches `SN` on and
  off; it is off by default and again when the host disconnects. Hosts that never send
  `CHAT ON`, such as Pat, see no change. Details in docs/PROTOCOL.md §4.1, §4.2.

### Merged from 0.3.2
- **Unproto and digipeaters.** Unproto bursts are never digipeated: a digipeater ignores
  kind 5 whatever its flags say, so a broadcast reaches only the stations that hear the
  sender. An Unproto burst is sent with flags 0 and a receiver ignores its flags. A
  digipeater's own broadcasts wait while a repeat is due, and after a repeat they wait for
  a clear channel again, so they do not step into the next station's answer. With
  `CHAT ON` on a routed session, `SN` is the S/N of the last hop. `sim-pair --digi` gives
  KISS ports to A and B only. Details in docs/PROTOCOL.md §2.3, §3.5 and §4.2.

## [0.3.2] - 2026-11-16

On-air compatible with 0.3.0 and 0.3.1 for direct sessions. Digipeating is new and
experimental: how a routed session looks on air may change in the next release, so the
end stations and the digipeaters of a routed session should all run 0.3.2.

### Added
- **Digipeating.** `CONNECT <mycall> <target> VIA <d1> [<d2>]` connects through up to
  two VardeFM digipeaters, as in VARA FM. `vardefm modem --digi <call>` makes a
  station repeat the sessions routed through that call, with or without a host
  connected. Each digipeater repeats every burst; acknowledgements and retries stay end
  to end, and a codeword a digipeater could not decode is passed on as void so the
  sender resends it. The end stations wait longer before retrying, by the repeats' airtime
  plus `--hop-margin` (default 0.5 s) per digipeater. `sim-pair --digi <call>` puts
  digipeaters between A and B, which then hear only their neighbours. On air, every burst
  of a routed session is marked in new header flag bits, and its connect bursts carry a
  `VFM2` payload; direct sessions are unchanged and still work with older builds, and
  digipeaters never repeat them. See docs/PROTOCOL.md §3.4. (#24, #31, reviewed by
  @mustig)
- **Performance gates.** `level_gate` and `fer_gate` are ignored tests, run by hand in
  release mode, that fail when decoding performance moves. Per mode and level, the CNR
  at which 10 % of codewords fail, and per mode and drive level the CNR at which 10 % of
  headers fail (over random header fields), are recorded in
  `crates/vardefm-modem/perf/levels.toml`; per LDPC code, the Eb/N0 of 1 % FER in
  `crates/vardefm-fec/perf/ldpc.toml`. `level_sweep` and `fer_curve` with `WRITE=1`
  record them again. The figures in `docs/PROTOCOL.md` §2.2 and §2.4 now refer to these
  files. (#13, thanks @mustig)
- **Detector harness.** `detector_eval` is an ignored test that measures how often a burst
  detector leads to a decoded burst, against decoding from the known burst position. It
  changes nothing in the modem. (#6, thanks @mustig)

### Changed
- **Busy detection measures only the carrier band** (422–2672 Hz narrow, 400–6000 Hz wide).
  A CTCSS tone, mains hum, a DC step or hiss above the band no longer reads as a busy
  channel, and no longer hides a signal inside the band. A keyed carrier with only a CTCSS
  tone on it is not busy, which lets the modem work through a repeater's tail. Hosts see
  fewer `BUSY ON` lines. (#7, thanks @mustig)
- After its own transmission the modem measures nothing for busy detection until received
  audio comes back (a handheld getting back on receive, a VOX interface's hang time, at
  most 1 s), nor for 20 ms after that. On a repeater that stays keyed with a CTCSS tone,
  the tone came back abruptly and the band filter read that as busy for 150 ms after
  every burst, which held back the modem's next transmission. A busy hold from before a
  transmission no longer carries over it. (#10)
- On the radio, session ids and retry delays are seeded from the operating system's
  randomness. The process id alone could repeat between stations started from the same
  system image, which then drew the same session ids.

### Fixed
- `cargo clippy -- -D warnings` passes again with Rust 1.100 (`needless_range_loop` in the
  link tests).
- A NaN, an Inf or a sample far beyond full scale from the sound card no longer loses a
  burst it falls in or shortly before, and cannot leave busy detection deaf; the last
  good sample takes its place. (#10)
- A transfer could stop for good, with the session still connected, after lost bursts
  and a change of speed level. When data that had arrived ahead of a gap was sent again
  at a faster level, the receiver acknowledged the longer copy but kept the shorter one,
  so the sender never sent the difference again. Only the receiving side changes: a
  station with this fix receives correctly from any version. (#29, thanks @mustig)
- Two stations talking directly could drop their session when both started a burst at
  the same moment. Both then retried after the same wait, within 0.4 s of each other,
  and a retry did not give way to a busy channel, so every retry collided. A retry now
  gives way, as it already did through digipeaters, and answers the other end's burst
  instead. In the simulator this dropped 1 run in 4 with both ends sending at once.

## [0.3.1] - 2026-11-09

On-air compatible with 0.3.0.

### Added
- **Receive level advice.** `vardefm modem --levels` prints the receive level every 2 s
  while idle, with advice for the radio's volume knob. The modem always shows each
  received burst's peak level and warns, at most every 30 s, when bursts are too loud or
  too quiet or when received audio clips. `vardefm monitor` gives the same advice.
  `RxBurst` carries the burst's audio level (`AudioLevel`).

### Changed
- `vardefm ptt-test --ptt vox` now says that VardeFM keys nothing with VOX and points to
  `vardefm tone`, instead of reporting a 2-second key-up that never happened.
- `docs/RADIO.md` covers USB sound dongles that key the radio by VOX, and how the VOX
  hang time eats into the other station's leader.

### Fixed
- **The modem never transmitted with the radio's squelch open.** The steady hiss
  counted as a busy channel (anything above −40 dBFS did), so a call waited for a free
  channel until it gave up. The busy detector now compares the audio with the
  background level of the last 2 s and needs 6 dB more, so a steady hiss is not busy;
  with the squelch closed it behaves as before. It also ignores a DC offset from the
  sound card. `docs/RADIO.md` now recommends a squelch that closes when nobody
  transmits, and explains what an open squelch costs.
- The idle level meter (`modem --levels`, `monitor`) no longer says "turn the radio
  volume up" when the squelch is simply closed.
- **DISCONNECT could overtake data** that the host wrote just before it, on a busy
  computer. The data port reader timed its "socket empty" mark after the read had timed
  out, so a pause of the reader thread could make data that arrived meanwhile count as
  already delivered. The mark now uses the time the read began. DISCONNECT also waits until
  the data socket is still empty 50 ms after the command, which covers data that has not
  yet left the host when the host writes more than the socket buffers hold. Under heavy
  CPU load the server test failed 3 times in 30 before and 0 times in 150 after.

## [0.3.0] - 2026-11-03

**Not on-air compatible with 0.2.x.** The LDPC codes, the per-level transmit drive and the
rate-adaptation thresholds all changed. Both stations must upgrade.

### Changed
- **LDPC codes** are now built with progressive edge growth (PEG) and an irregular
  information-degree profile, and decoded with layered offset min-sum (offset 0.5) instead
  of normalized min-sum. At 1 % frame error rate the rate-1/2 code needs 1.5 dB Eb/N0
  instead of 3.1 dB, the header code 2.2 dB instead of 3.7 dB; the other rates gain
  0.3–0.5 dB. The normative construction in `docs/PROTOCOL.md` §2.4 is rewritten.
- **Transmit drive is set per speed level.** BPSK and QPSK bursts go out louder than
  64QAM bursts (wide: RMS 0.50 / 0.40 / 0.30 for levels 0–2 / 3–4 / 5–6; narrow: 0.30 /
  0.30 / 0.25). Peaks are limited by two passes of zero-phase clip-and-filter, so
  out-of-band splatter stays more than 30 dB down. Connect requests and acks are now the
  loudest bursts: calibrate deviation while the modem sends a connect request (see
  `docs/RADIO.md`).
- **Receiver channel estimate** is trained on the decoded header symbols as well as the
  preamble, each weighted by the inverse of its noise so a click on a header symbol does
  not corrupt the estimate. A per-symbol noise scale down-weights payload symbols hit by
  an FM click or squelch pop so one bad symbol no longer sinks a codeword.
- **Rate adaptation** thresholds were re-measured on a 0.25 dB grid. Another level's SNR
  is predicted from the measured burst with a drive-and-ceiling model
  (`1/snr = 1/(channel · drive²) + 1/ceiling`), so the link no longer stalls below the
  fastest level on a strong signal.
- Speed level 6 (64QAM 5/6) decodes error-free from about 16.5 dB carrier-to-noise in
  narrow mode and 24.5 dB in wide mode (was 20 dB and 28 dB). In the simulator a 2 × 10 kB
  transfer at 80 ppm clock error takes 25–40 % less time than 0.2.1 at moderate signal.
- The modem builds each distinct LDPC code once at start-up.

### Known limitations
- Decoding the highest levels costs up to about 45 % more CPU than 0.2.1. Desktop PCs have
  ample headroom; on a Raspberry Pi 3 check `vardefm bench` and use `--max-level` if it
  reports a level as too slow.

## [0.2.1] - 2026-10-17

### Added
- macOS support: release archives for Apple Silicon and Intel, CI tests on macOS.

## [0.2.0] - 2026-10-17

### Added
- Raspberry Pi: GPIO PTT, the `bench` command, multi-core decoding and `--max-level`.
- The user guide ships as `README.md` inside the release archives.

## [0.1.0] - 2026-10-17

First release: real-valued OFDM modem for FM radios (narrow and wide modes), LDPC error
correction with seven speed levels, selective-repeat ARQ link layer, VARA-compatible TCP
host interface, `sim-pair` virtual radio pair, sound card I/O with serial, CM108 and
GPIO PTT, and release builds for Windows, Linux and Raspberry Pi.

[Unreleased]: https://github.com/notepid/vardeFM/compare/v0.3.2...HEAD
[0.3.2]: https://github.com/notepid/vardeFM/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/notepid/vardeFM/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/notepid/vardeFM/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/notepid/vardeFM/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/notepid/vardeFM/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/notepid/vardeFM/releases/tag/v0.1.0
