//! The `lgp-amiga/1` build side on a made-up game (no game data). Every check is also run on something broken, and
//! must refuse it.

use std::sync::atomic::{AtomicI64, Ordering};

use native_engine::audio::Sample;
use native_engine::game::{Ctx, Flow, Game, GameInfo, Options, Spec};
use native_engine::gfx::Frame;
use native_engine::input::{Action, Bindings};
use native_engine::lgp_link::{serve, to_rgba};
use native_engine::pack::Pack;

static DIRTY: AtomicI64 = AtomicI64::new(0);

struct Dummy {
    x: i64,
    rng: u32,
    keys: i64,
    leak: bool,
    boom: bool,
}

impl Game for Dummy {
    fn tick(&mut self, cx: &mut Ctx) -> Flow {
        let i = cx.input;
        self.x += i.held(Action::Right) as i64 - i.held(Action::Left) as i64;
        self.x += i64::from(i.motion.0) * 1000;
        self.keys += i.pressed(Action::Start) as i64;
        self.rng = self.rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        assert!(!(self.boom && i.held(Action::Fire2)), "boom");
        if cx.tick == 1 {
            let s = Sample {
                data: std::sync::Arc::new(vec![100; 100_000]),
                rate: 8000.0,
            };
            cx.audio.play(4, &s, 8000.0, 64, 0.0);
        }
        if self.leak {
            // state that survives a new game: what a replay must catch
            self.x += DIRTY.fetch_add(1, Ordering::SeqCst);
        }
        Flow::Continue
    }
    fn render(&self, frame: &mut Frame) {
        let c = 0x0012_3456 ^ (self.rng >> 8) & 0x0F;
        frame.direct = Some(vec![c, self.x as u32, 0xFF00_00FF, 0]);
    }
    fn state(&self) -> Vec<(String, i64)> {
        vec![("x".into(), self.x), ("keys".into(), self.keys)]
    }
}

fn make(_: &Pack, o: &Options, leak: bool, boom: bool) -> Box<dyn Game> {
    Box::new(Dummy {
        x: 0,
        rng: o.seed.unwrap_or(0),
        keys: 0,
        leak,
        boom,
    })
}

fn spec(leak: bool, boom: bool) -> Spec {
    Spec {
        info: GameInfo {
            title: "Dummy".into(),
            id: "dummy".into(),
            width: 2,
            height: 2,
            tick_hz: 50,
            bindings: Bindings::joystick_game(),
            sheet: Default::default(),
            effect_voices: 1,
        },
        make: match (leak, boom) {
            (true, _) => |p, o| Ok(make(p, o, true, false)),
            (_, true) => |p, o| Ok(make(p, o, false, true)),
            _ => |p, o| Ok(make(p, o, false, false)),
        },
    }
}

fn pack() -> Pack {
    Pack::new(
        serde_json::json!({"format": "native-asset-pack/1", "assets": []}),
        Default::default(),
    )
    .unwrap()
}

enum Req<'a> {
    L(&'a str),
    Restore(&'a [u8]),
}

fn talk(sp: &Spec, seed: u32, reqs: &[Req]) -> Vec<u8> {
    let mut input = Vec::new();
    for r in reqs {
        match r {
            Req::L(l) => input.extend_from_slice(format!("{l}\n").as_bytes()),
            Req::Restore(d) => {
                input.extend_from_slice(format!("restore {}\n", d.len()).as_bytes());
                input.extend_from_slice(d);
            }
        }
    }
    let mut out = Vec::new();
    serve(sp, &pack(), seed, &input[..], &mut out).unwrap();
    out
}

/// Reads answers as LGP does: a line, then exactly the bytes it names. Err on any framing fault.
fn read(mut b: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut all = Vec::new();
    while !b.is_empty() {
        let end = b.iter().position(|c| *c == b'\n').ok_or("no line end")?;
        let line = String::from_utf8(b[..end].to_vec()).map_err(|_| "not text")?;
        b = &b[end + 1..];
        let w: Vec<&str> = line.split(' ').collect();
        let len = match w[0] {
            "frame" | "audio" => w.get(4),
            "data" => w.get(1),
            "ok" | "err" | "pc" | "state" | "lgp-amiga/1" => None,
            _ => return Err(format!("framing fault at {line:?}")),
        };
        let len: usize = len.map_or(Ok(0), |l| l.parse().map_err(|_| "bad length"))?;
        if b.len() < len {
            return Err("payload cut short".into());
        }
        all.push((line, b[..len].to_vec()));
        b = &b[len..];
    }
    Ok(all)
}

use Req::{Restore, L};

#[test]
fn state_gives_the_games_values_as_they_are_now() {
    let reqs = [L("input L"), L("step 2"), L("state"), L("quit")];
    let out = talk(&spec(false, false), 1, &reqs);
    let a = read(&out).unwrap();
    assert_eq!(a[3].0, "state x=fffffffffffffffe keys=0");
}

#[test]
fn every_verb_answers_as_lgp_reads_it() {
    let reqs = [
        L("step 2"),
        L("pc"),
        L("state"),
        L("frame"),
        L("audio"),
        L("audio"),
        L("step 3"),
        L("audio"),
        L("reset"),
        L("input zz"),
        L("nonsense"),
        L("quit"),
    ];
    let out = talk(&spec(false, false), 1, &reqs);
    let a = read(&out).unwrap();
    let lines: Vec<&str> = a.iter().map(|x| x.0.as_str()).collect();
    assert_eq!(
        lines[..10],
        [
            "lgp-amiga/1 50 1",
            "ok 2",
            "pc -",
            "state x=0 keys=0",
            "frame 2 2 2 16",
            "audio 0 44100 2 7056",
            "audio 2 44100 2 0",
            "ok 5",
            "audio 2 44100 2 10584",
            "ok 0",
        ]
    );
    assert!(lines[10].starts_with("err ") && lines[11].starts_with("err "));
    assert_eq!(lines[12], "ok");
    assert!(a[5].1.iter().any(|b| *b != 0), "the sound is silent");
    // negative control: one stray newline after the frame's bytes breaks the reading
    let at = out
        .windows(15)
        .position(|w| w == b"frame 2 2 2 16\n")
        .unwrap()
        + 15
        + 16;
    let mut bad = out.clone();
    bad.insert(at, b'\n');
    assert!(read(&bad).is_err());
}

#[test]
fn frames_are_rgba_and_opaque() {
    let argb = [0xFFFF_0000u32, 0xFF00_FF00, 0xFF00_00FF, 0x0011_2233];
    let want = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [0x11, 0x22, 0x33, 255],
    ]
    .concat();
    assert_eq!(to_rgba(&argb), want);
    // negative control: the headless runner's bytes as they are (B,G,R,A) are not what is wanted
    let raw: Vec<u8> = argb.iter().flat_map(|p| p.to_le_bytes()).collect();
    assert_ne!(raw, want);
}

/// Snapshot after holding right, then the same future twice with another future between.
fn branch(sp: &Spec) -> Vec<(String, Vec<u8>)> {
    let first = talk(
        sp,
        7,
        &[
            L("input R"),
            L("step 20"),
            L("input N0300"),
            L("step 1"),
            L("snapshot"),
        ],
    );
    let snap = read(&first).unwrap().pop().unwrap().1;
    let out = talk(
        sp,
        7,
        &[
            Restore(&snap),
            L("input R"),
            L("step 10"),
            L("frame"),
            L("input L"),
            L("step 9"),
            L("frame"),
            Restore(&snap),
            L("input R"),
            L("step 10"),
            L("frame"),
            Restore(&snap),
            L("step 10"),
            L("frame"),
        ],
    );
    read(&out).unwrap()
}

#[test]
fn restore_replays_and_branches() {
    let a = branch(&spec(false, false));
    assert_eq!(a[1].0, "ok 21");
    assert_eq!(a[4], a[11], "the same future after restore");
    assert_ne!(a[4].1, a[7].1, "another future differs");
    assert_ne!(a[4].1, a[14].1, "a restored build holds nothing");
    // negative control: a game that keeps state outside itself is refused, not silently replayed
    let b = branch(&spec(true, false));
    assert!(
        b[1].0.starts_with("err the replay did not reach"),
        "{}",
        b[1].0
    );
}

#[test]
fn a_damaged_snapshot_is_refused() {
    let sp = spec(false, false);
    let first = talk(&sp, 1, &[L("step 4"), L("snapshot")]);
    let mut snap = read(&first).unwrap().pop().unwrap().1;
    let good = read(&talk(&sp, 1, &[Restore(&snap)])).unwrap();
    assert_eq!(good[1].0, "ok 4");
    snap[11] ^= 1;
    let bad = read(&talk(&sp, 1, &[Restore(&snap), L("step 1")])).unwrap();
    assert!(bad[1].0.starts_with("err not a snapshot"), "{}", bad[1].0);
    assert_eq!(bad[2].0, "ok 1", "the running game is untouched");
}

#[test]
fn the_seed_decides_the_run() {
    let run = |seed| talk(&spec(false, false), seed, &[L("step 30"), L("frame")]);
    assert_eq!(run(42), run(42));
    // negative control
    assert_ne!(run(42), run(43 << 8));
}

#[test]
fn a_panic_is_an_err_until_reset() {
    let out = talk(
        &spec(false, true),
        1,
        &[
            L("input X"),
            L("step 3"),
            L("frame"),
            L("reset"),
            L("step 2"),
        ],
    );
    let a = read(&out).unwrap();
    assert_eq!(a[2].0, "err panic: boom");
    assert!(a[3].0.starts_with("err the game panicked"));
    assert_eq!((a[4].0.as_str(), a[5].0.as_str()), ("ok 0", "ok 2"));
    // negative control: a game that does not panic answers the same requests with ok
    let fine = read(&talk(&spec(false, false), 1, &[L("input X"), L("step 3")])).unwrap();
    assert_eq!(fine[2].0, "ok 3");
}

#[test]
fn keys_and_legacy_tokens_reach_the_game_once() {
    // 0x44 is Return (Start in a joystick game); "E" is the old token for the same tap
    for token in ["K44", "E"] {
        let input = format!("input {token}");
        let reqs = [L(&input), L("step 3"), L("snapshot")];
        let snap = read(&talk(&spec(false, false), 1, &reqs))
            .unwrap()
            .pop()
            .unwrap()
            .1;
        let a = read(&talk(&spec(false, false), 1, &[Restore(&snap)])).unwrap();
        assert_eq!(a[1].0, "ok 3", "{token}");
    }
    let frame = |token: &str| {
        let input = format!("input {token}");
        talk(
            &spec(false, false),
            1,
            &[L(&input), L("step 3"), L("snapshot")],
        )
    };
    let state_hash = |b: Vec<u8>| read(&b).unwrap().pop().unwrap().1[14..22].to_vec();
    assert_eq!(state_hash(frame("K44")), state_hash(frame("E")));
    // negative control: a key with no binding does not count a Start
    assert_ne!(state_hash(frame("K44")), state_hash(frame("K20")));
}

#[cfg(feature = "lgp-remote")]
#[test]
fn a_client_drives_the_build_over_a_local_socket_and_only_a_local_one() {
    use native_engine::lgp_link::{listen_from, serve_listen};
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let server = std::thread::spawn(move || {
        serve_listen(
            &spec(false, false),
            &pack(),
            Some(7),
            &format!("tcp:127.0.0.1:{port}"),
        )
    });
    let mut c = loop {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(c) => break c,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(20)),
        }
    };
    let mut r = BufReader::new(c.try_clone().unwrap());
    let mut line = String::new();
    r.read_line(&mut line).unwrap();
    assert!(line.starts_with("lgp-amiga/1 "), "{line}");
    c.write_all(b"step 3\nquit\n").unwrap();
    line.clear();
    r.read_line(&mut line).unwrap();
    assert!(line.starts_with("ok"), "{line}");
    server.join().unwrap().unwrap();

    // Refused: an address others could reach, a name with no scheme, and the flag without an address.
    for bad in ["tcp:0.0.0.0:0", "127.0.0.1:1", "tcp:nonsense"] {
        assert!(
            serve_listen(&spec(false, false), &pack(), None, bad).is_err(),
            "{bad}"
        );
    }
    let args = vec!["x".to_string(), "--lgp-listen".to_string()];
    assert!(listen_from(&args, &spec(false, false), &pack(), None)
        .unwrap()
        .is_err());
    assert!(listen_from(&args[..1], &spec(false, false), &pack(), None).is_none());
}
