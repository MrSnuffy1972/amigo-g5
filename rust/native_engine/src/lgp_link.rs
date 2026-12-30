//! `lgp-amiga/1`, the build side: any game on this engine is driven by LGP over stdin and stdout (`--lgp-amiga1
//! [--seed N]`, headless). The contract is LGP's `crates/lgp-core/src/amiga/link.rs` and
//! `docs/LGP-AMIGO-INTERFACE.md`. Nothing here asks more of a game than `Game` already gives.
//!
//! - Frames are rendered only when asked and sent as RGBA8 with opaque alpha.
//! - A snapshot is the seed and the tick-stamped input tokens; restore replays them on a new game, and refuses when
//!   the replayed picture or state differs from the snapshot's.
//! - A panic in the game answers `err` and the game is unusable until `reset` or `restore`.
//! - `pc` and `state` answer `-`: a rewrite has no 68000 PC and no chip registers.

use std::io::{BufRead, Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::audio::Mixer;
use crate::game::{Ctx, Flow, Game, Options, Spec};
use crate::gfx::Frame;
use crate::headless::OUT_RATE;
use crate::input::{Action, Host, Mapper};
use crate::pack::{fnv1a64, Pack};
use crate::save::Save;

pub const FLAG: &str = "--lgp-amiga1";
/// The seed when none is given: never the clock, so the greeting's "deterministic" is true.
pub const DEFAULT_SEED: u32 = 1;
const MAX_PAYLOAD: usize = 64 << 20;
const MAX_LINE: usize = 1 << 20;
const MAX_TOKEN: usize = 15;
/// Unread sound kept (samples); older sound is dropped and the start tick moved on.
const MAX_AUDIO: usize = MAX_PAYLOAD / 4;
const MAGIC: &[u8; 4] = b"LGPR";
/// Tape entry (not a harness token): everything let go, as after a restore.
const RELEASE: &str = "!";

/// The pad controls of a harness token, in `Session::pads` bit order: port 2, port 1, mouse buttons.
const PADS: [char; 13] = [
    'U', 'D', 'L', 'R', 'F', 'X', 'u', 'd', 'l', 'r', 'f', 'V', 'W',
];

/// `0xAARRGGBB` pixels as RGBA8 bytes, alpha forced opaque.
pub fn to_rgba(argb: &[u32]) -> Vec<u8> {
    argb.iter()
        .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, 0xFF])
        .collect()
}

/// The SDL scancode name of an Amiga raw key, for the keys a game can bind.
fn key_name(code: u8) -> Option<String> {
    let row = |first: u8, keys: &str| {
        code.checked_sub(first)
            .and_then(|i| keys.chars().nth(i as usize))
            .map(String::from)
    };
    let named = match code {
        0x01..=0x0A => return row(0x01, "1234567890"),
        0x10..=0x19 => return row(0x10, "QWERTYUIOP"),
        0x20..=0x28 => return row(0x20, "ASDFGHJKL"),
        0x31..=0x3A => return row(0x31, "ZXCVBNM,./"),
        0x50..=0x59 => return Some(format!("F{}", code - 0x4F)),
        0x40 => "Space",
        0x41 => "Backspace",
        0x42 => "Tab",
        0x43 => "Keypad Enter",
        0x44 => "Return",
        0x45 => "Escape",
        0x46 => "Delete",
        0x4C => "Up",
        0x4D => "Down",
        0x4E => "Right",
        0x4F => "Left",
        0x5F => "Help",
        0x60 => "Left Shift",
        0x61 => "Right Shift",
        0x63 => "Left Ctrl",
        0x64 => "Left Alt",
        0x65 => "Right Alt",
        _ => return None,
    };
    Some(named.into())
}

/// One running game and everything a tick touches.
struct Session {
    game: Box<dyn Game>,
    mapper: Mapper,
    mixer: Mixer,
    save: Save,
    seed: u32,
    tick: u32,
    quit: bool,
    pads: u16,
    tape: Vec<(u32, String)>,
    audio: Vec<i16>,
    audio_start: u32,
}

impl Session {
    fn new(spec: &Spec, pack: &Pack, seed: u32) -> Result<Session, String> {
        let info = &spec.info;
        Ok(Session {
            game: (spec.make)(pack, &Options { seed: Some(seed) })?,
            mapper: Mapper::new(info.bindings.clone()),
            mixer: Mixer::new(OUT_RATE, info.tick_hz, info.effect_voices),
            save: Save::memory(),
            seed,
            tick: 0,
            quit: false,
            pads: 0,
            tape: Vec::new(),
            audio: Vec::new(),
            audio_start: 0,
        })
    }

    /// One tick, in the order of the headless runner.
    fn advance(&mut self, tick_hz: u32) {
        self.tick += 1;
        let input = self.mapper.tick();
        let flow = self.game.tick(&mut Ctx {
            input: &input,
            audio: &mut self.mixer,
            save: &mut self.save,
            tick: self.tick,
        });
        self.mixer
            .render((OUT_RATE / tick_hz.max(1)) as usize, &mut self.audio);
        if self.audio.len() > MAX_AUDIO {
            let per = (OUT_RATE / tick_hz.max(1)) as usize * 2;
            let drop = (self.audio.len() - MAX_AUDIO).div_ceil(per);
            self.audio.drain(..drop * per);
            self.audio_start += drop as u32;
        }
        self.quit |= flow == Flow::Quit;
    }

    /// Applies one harness script token and records it.
    fn token(&mut self, t: &str) -> Result<(), String> {
        let bad = || format!("not a harness script token: {t:?}");
        if t == RELEASE {
            self.mapper.release_all();
            self.pads = 0;
        } else if t.is_empty() || t.len() > MAX_TOKEN || !t.is_ascii() {
            return Err(bad());
        } else if matches!(t.as_bytes()[0], b'K' | b'P' | b'Q') && t.len() == 3 {
            let code = u8::from_str_radix(&t[1..], 16).map_err(|_| bad())?;
            if code > 0x7F {
                return Err(bad());
            }
            match key_name(code) {
                Some(name) => {
                    if t.starts_with(['K', 'P']) {
                        self.mapper.handle(&Host::Key(name.clone(), true));
                    }
                    if t.starts_with(['K', 'Q']) {
                        self.mapper.handle(&Host::Key(name, false));
                    }
                }
                None => eprintln!("lgp-amiga1: key {code:#04x} has no binding name; ignored"),
            }
        } else if t.starts_with('N') && t.len() == 5 {
            let v = u16::from_str_radix(&t[1..], 16).map_err(|_| bad())?;
            let (dx, dy) = ((v >> 8) as u8 as i8, v as u8 as i8);
            self.mapper.handle(&Host::MouseMove(dx.into(), dy.into()));
        } else {
            if !t.chars().all(|c| "UDLRFXudlrfVWMSE1-".contains(c)) {
                return Err(bad());
            }
            self.pads(t);
            // The old tokens' taps (Space, Return, F1); replayed with the pad token, not recorded apart.
            for (c, name) in [('S', "Space"), ('E', "Return"), ('1', "F1")] {
                if t.contains(c) {
                    self.mapper.handle(&Host::Key(name.into(), true));
                    self.mapper.handle(&Host::Key(name.into(), false));
                }
            }
        }
        self.tape.push((self.tick, t.to_string()));
        Ok(())
    }

    /// A pad token states everything held on both ports.
    fn pads(&mut self, t: &str) {
        let mut now = 0u16;
        for (i, c) in PADS.iter().enumerate() {
            if t.contains(*c) || (*c == 'V' && t.contains('M')) {
                now |= 1 << i;
            }
        }
        let two = self
            .mapper
            .bindings
            .keys
            .iter()
            .any(|k| matches!(k.1, crate::input::Bind::P2(_)));
        for (i, c) in PADS.iter().enumerate() {
            let down = now & (1 << i) != 0;
            if down == (self.pads & (1 << i) != 0) {
                continue;
            }
            let src = format!("amiga:{c}");
            let touch = |a| Host::Touch(src.clone(), a, down);
            let event = match c {
                'U' => touch(Action::Up),
                'D' => touch(Action::Down),
                'L' => touch(Action::Left),
                'R' => touch(Action::Right),
                'F' => touch(Action::Fire),
                'X' => touch(Action::Fire2),
                'V' => touch(Action::Primary),
                'W' => touch(Action::Secondary),
                // Port 1 is a second player where the game has one; a one-player game reads it as its joystick.
                _ => {
                    let b = match c {
                        'u' => "dpad_up",
                        'd' => "dpad_down",
                        'l' => "dpad_left",
                        'r' => "dpad_right",
                        _ => "a",
                    };
                    if two {
                        Host::PlayerPad(1, b.into(), down)
                    } else {
                        let a = match c {
                            'u' => Action::Up,
                            'd' => Action::Down,
                            'l' => Action::Left,
                            'r' => Action::Right,
                            _ => Action::Fire,
                        };
                        touch(a)
                    }
                }
            };
            self.mapper.handle(&event);
        }
        self.pads = now;
    }

    fn frame(&self, spec: &Spec) -> Result<Vec<u8>, String> {
        let (w, h) = (spec.info.width, spec.info.height);
        let mut frame = Frame::new(w, h);
        let mut argb = Vec::new();
        self.game.render(&mut frame);
        frame.to_argb(&mut argb);
        if argb.len() != w * h {
            return Err(format!("the game drew {} pixels, not {w}x{h}", argb.len()));
        }
        Ok(to_rgba(&argb))
    }

    /// The picture and the named state, to check a replay against.
    fn hash(&self, spec: &Spec) -> Result<u64, String> {
        let mut b = self.frame(spec)?;
        for (k, v) in self.game.state() {
            b.extend_from_slice(k.as_bytes());
            b.extend_from_slice(&v.to_le_bytes());
        }
        Ok(fnv1a64(&b))
    }

    fn snapshot(&self, spec: &Spec) -> Result<Vec<u8>, String> {
        let mut b = MAGIC.to_vec();
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&self.seed.to_le_bytes());
        b.extend_from_slice(&self.tick.to_le_bytes());
        b.extend_from_slice(&self.hash(spec)?.to_le_bytes());
        b.extend_from_slice(&(self.tape.len() as u32).to_le_bytes());
        for (tick, t) in &self.tape {
            b.extend_from_slice(&tick.to_le_bytes());
            b.push(t.len() as u8);
            b.extend_from_slice(t.as_bytes());
        }
        let sum = fnv1a64(&b);
        b.extend_from_slice(&sum.to_le_bytes());
        if b.len() > MAX_PAYLOAD {
            return Err("the snapshot is over 64 MiB".into());
        }
        Ok(b)
    }

    /// A new game replayed to the snapshot, then everything let go.
    fn restore(spec: &Spec, pack: &Pack, data: &[u8]) -> Result<Session, String> {
        const BAD: &str = "not a snapshot of this build (damaged or cut short)";
        let body = data.len().checked_sub(8).ok_or(BAD)?;
        let (mut b, sum) = data.split_at(body);
        if fnv1a64(b).to_le_bytes() != sum {
            return Err(BAD.into());
        }
        let u32_of = |x: &[u8]| u32::from_le_bytes([x[0], x[1], x[2], x[3]]);
        if take(&mut b, 4)? != MAGIC || take(&mut b, 2)? != 1u16.to_le_bytes() {
            return Err(BAD.into());
        }
        let seed = u32_of(take(&mut b, 4)?);
        let target = u32_of(take(&mut b, 4)?);
        let mut hash = [0; 8];
        hash.copy_from_slice(take(&mut b, 8)?);
        let count = u32_of(take(&mut b, 4)?);
        let mut s = Session::new(spec, pack, seed)?;
        for _ in 0..count {
            let at = u32_of(take(&mut b, 4)?);
            let len = take(&mut b, 1)?[0] as usize;
            let t = std::str::from_utf8(take(&mut b, len)?).map_err(|_| BAD)?;
            if at < s.tick || at > target {
                return Err(BAD.into());
            }
            while s.tick < at && !s.quit {
                s.advance(spec.info.tick_hz);
                s.audio.clear();
            }
            s.token(t)?;
        }
        while s.tick < target && !s.quit {
            s.advance(spec.info.tick_hz);
            s.audio.clear();
        }
        if s.tick != target || s.hash(spec)? != u64::from_le_bytes(hash) {
            return Err("the replay did not reach the snapshot's picture and state".into());
        }
        s.token(RELEASE)?;
        s.audio.clear();
        s.audio_start = s.tick;
        Ok(s)
    }
}

/// The next `n` bytes of a snapshot.
fn take<'a>(b: &mut &'a [u8], n: usize) -> Result<&'a [u8], String> {
    if b.len() < n {
        return Err("not a snapshot of this build (cut short)".into());
    }
    let (head, tail) = b.split_at(n);
    *b = tail;
    Ok(head)
}

/// The reply line and its payload.
type Reply = (String, Vec<u8>);

/// The game's named values as `NAME=HEX` words, negative numbers in two's complement; `state -` when it names none.
/// A name holding a space or `=` would break the line, so it is left out.
fn state_line(s: &Session) -> String {
    let words: Vec<String> = s
        .game
        .state()
        .into_iter()
        .filter(|(k, _)| !k.is_empty() && !k.contains(|c: char| c.is_whitespace() || c == '='))
        .map(|(k, v)| format!("{k}={:x}", v as u64))
        .collect();
    if words.is_empty() {
        "state -".into()
    } else {
        format!("state {}", words.join(" "))
    }
}

struct Server<'a> {
    spec: &'a Spec,
    pack: &'a Pack,
    seed: u32,
    s: Session,
    broken: bool,
}

impl Server<'_> {
    fn answer(&mut self, cmd: &str, arg: &str, payload: &[u8]) -> Result<Reply, String> {
        let ok_tick = |s: &Session| (format!("ok {}", s.tick), Vec::new());
        match cmd {
            "reset" => {
                self.s = Session::new(self.spec, self.pack, self.seed)?;
                self.broken = false;
                return Ok(ok_tick(&self.s));
            }
            "restore" => {
                self.s = Session::restore(self.spec, self.pack, payload)?;
                self.broken = false;
                return Ok(ok_tick(&self.s));
            }
            "pc" => return Ok(("pc -".into(), Vec::new())),
            "state" => return Ok((state_line(&self.s), Vec::new())),
            _ => {}
        }
        if self.broken {
            return Err("the game panicked earlier; reset or restore".into());
        }
        let s = &mut self.s;
        Ok(match cmd {
            "step" => {
                let n: u32 = arg.parse().map_err(|_| "step needs a number")?;
                if s.quit && n > 0 {
                    return Err(format!("the game quit at tick {}", s.tick));
                }
                for _ in 0..n {
                    if s.quit {
                        break;
                    }
                    s.advance(self.spec.info.tick_hz);
                }
                ok_tick(s)
            }
            "input" => {
                s.token(arg)?;
                ("ok".into(), Vec::new())
            }
            "frame" => {
                let f = s.frame(self.spec)?;
                let (w, h) = (self.spec.info.width, self.spec.info.height);
                (format!("frame {} {w} {h} {}", s.tick, f.len()), f)
            }
            "audio" => {
                let bytes: Vec<u8> = s.audio.iter().flat_map(|v| v.to_le_bytes()).collect();
                let line = format!("audio {} {OUT_RATE} 2 {}", s.audio_start, bytes.len());
                s.audio.clear();
                s.audio_start = s.tick;
                (line, bytes)
            }
            "snapshot" => {
                let b = s.snapshot(self.spec)?;
                (format!("data {}", b.len()), b)
            }
            _ => return Err(format!("unknown request {cmd:?}")),
        })
    }
}

fn panic_text(p: Box<dyn std::any::Any + Send>) -> String {
    p.downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown".into())
}

/// Greets, then answers requests until `quit` or the end of input.
pub fn serve(
    spec: &Spec,
    pack: &Pack,
    seed: u32,
    mut input: impl BufRead,
    mut out: impl Write,
) -> Result<(), String> {
    let io = |e: std::io::Error| format!("serving the link: {e}");
    let mut server = Server {
        spec,
        pack,
        seed,
        s: Session::new(spec, pack, seed)?,
        broken: false,
    };
    writeln!(out, "lgp-amiga/1 {} 1", spec.info.tick_hz).map_err(io)?;
    out.flush().map_err(io)?;
    loop {
        let mut line = Vec::new();
        let n = (&mut input)
            .take(MAX_LINE as u64 + 1)
            .read_until(b'\n', &mut line)
            .map_err(io)?;
        if n == 0 {
            return Ok(());
        }
        // After an over-long line or payload the stream cannot be followed, so the build stops.
        if n > MAX_LINE {
            writeln!(out, "err the request line is over 1 MiB").map_err(io)?;
            return out.flush().map_err(io);
        }
        let line = String::from_utf8_lossy(&line).trim().to_string();
        if line == "quit" {
            writeln!(out, "ok").map_err(io)?;
            return out.flush().map_err(io);
        }
        let (cmd, arg) = line.split_once(' ').unwrap_or((line.as_str(), ""));
        let arg = arg.trim();
        let mut payload = Vec::new();
        if cmd == "restore" {
            match arg.parse::<usize>() {
                Ok(len) if len <= MAX_PAYLOAD => {
                    payload = vec![0; len];
                    input.read_exact(&mut payload).map_err(io)?;
                }
                _ => {
                    writeln!(out, "err restore needs a length of at most 64 MiB").map_err(io)?;
                    return out.flush().map_err(io);
                }
            }
        }
        let (reply, bytes) =
            match catch_unwind(AssertUnwindSafe(|| server.answer(cmd, arg, &payload))) {
                Ok(Ok(r)) => r,
                Ok(Err(e)) => (format!("err {}", e.replace('\n', " ")), Vec::new()),
                Err(p) => {
                    server.broken = true;
                    let why = panic_text(p).replace('\n', " ");
                    (format!("err panic: {why}"), Vec::new())
                }
            };
        writeln!(out, "{reply}")
            .and_then(|_| out.write_all(&bytes))
            .and_then(|_| out.flush())
            .map_err(io)?;
    }
}

/// `serve` on this process's stdin and stdout.
pub fn serve_stdio(spec: &Spec, pack: &Pack, seed: Option<u32>) -> Result<(), String> {
    serve(
        spec,
        pack,
        seed.unwrap_or(DEFAULT_SEED),
        std::io::stdin().lock(),
        std::io::BufWriter::new(std::io::stdout().lock()),
    )
}

/// The argument that serves `lgp-amiga/1` on a local socket (feature `lgp-remote`).
pub const LISTEN_FLAG: &str = "--lgp-listen";

/// Serves one client on `addr`, then returns. `abstract:NAME` is a Linux or Android abstract socket (what
/// `adb forward tcp:0 localabstract:NAME` reaches, needing no Android permission); `tcp:127.0.0.1:PORT` is TCP.
/// Only this machine is listened to: any other TCP address is refused.
#[cfg(feature = "lgp-remote")]
pub fn serve_listen(spec: &Spec, pack: &Pack, seed: Option<u32>, addr: &str) -> Result<(), String> {
    let seed = seed.unwrap_or(DEFAULT_SEED);
    let io = |e: std::io::Error| format!("listening on {addr}: {e}");
    if let Some(a) = addr.strip_prefix("tcp:") {
        let a: std::net::SocketAddr = a.parse().map_err(|_| format!("not an address: {a}"))?;
        if !a.ip().is_loopback() {
            return Err(format!("{a} is not a loopback address"));
        }
        let (c, _) = std::net::TcpListener::bind(a)
            .map_err(io)?
            .accept()
            .map_err(io)?;
        c.set_nodelay(true).map_err(io)?;
        let r = std::io::BufReader::new(c.try_clone().map_err(io)?);
        return serve(spec, pack, seed, r, std::io::BufWriter::new(c));
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    if let Some(name) = addr.strip_prefix("abstract:") {
        #[cfg(target_os = "android")]
        use std::os::android::net::SocketAddrExt;
        #[cfg(target_os = "linux")]
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixListener};
        let a = SocketAddr::from_abstract_name(name).map_err(io)?;
        let (c, _) = UnixListener::bind_addr(&a)
            .map_err(io)?
            .accept()
            .map_err(io)?;
        let r = std::io::BufReader::new(c.try_clone().map_err(io)?);
        return serve(spec, pack, seed, r, std::io::BufWriter::new(c));
    }
    Err(format!("{addr}: use abstract:NAME or tcp:127.0.0.1:PORT"))
}

/// What a runner does with its arguments: `None` when they hold no `--lgp-listen`.
pub fn listen_from(
    args: &[String],
    spec: &Spec,
    pack: &Pack,
    seed: Option<u32>,
) -> Option<Result<(), String>> {
    let i = args.iter().position(|a| a == LISTEN_FLAG)?;
    let Some(addr) = args.get(i + 1) else {
        return Some(Err("--lgp-listen needs an address".into()));
    };
    #[cfg(feature = "lgp-remote")]
    return Some(serve_listen(spec, pack, seed, addr));
    #[cfg(not(feature = "lgp-remote"))]
    {
        let _ = (addr, spec, pack, seed);
        Some(Err("this build was made without lgp-remote".into()))
    }
}
