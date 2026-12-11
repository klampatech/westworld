//! The sound generator: every sound in the game, **synthesised**.
//!
//! Nothing here is a recording, a sample or a download (the brief's rule, and
//! the same rule the textures follow — D18): a footstep is filtered noise
//! with an envelope, a whinny is a pitch contour with vibrato, a gunshot is
//! a crack with a boom and two echoes. The output is 16-bit mono WAV at
//! 22.05 kHz, which is the whole of a footstep's bandwidth and a quarter of
//! the size of a 44.1 kHz file.
//!
//! Every sound is a pure function of its name and the project's one
//! deterministic generator (`westworld_core::SplitMix64`), so two runs write
//! byte-identical files — which is what lets a test say the pipeline is
//! reproducible instead of saying it usually is.

use std::f32::consts::TAU;
use std::path::Path;

use westworld_core::SplitMix64;

/// Samples a second. 22.05 kHz: a footstep, a hoof and a gunshot have
/// nothing above 11 kHz that a person can place in a game, and the files are
/// half the size.
pub const SAMPLE_RATE: u32 = 22_050;

/// One generated sound.
pub struct Sound {
    pub name: String,
    /// What the client uses it for: `step`, `break`, `place`, `hoof`,
    /// `whinny`, `ui`, `bed` or `oneshot`.
    pub kind: &'static str,
    /// Does it loop? A bed is written so its last sample runs into its first.
    pub looping: bool,
    pub samples: Vec<f32>,
}

impl Sound {
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / SAMPLE_RATE as f32
    }

    pub fn peak(&self) -> f32 {
        self.samples
            .iter()
            .fold(0.0f32, |peak, s| peak.max(s.abs()))
    }

    pub fn rms(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let sum: f32 = self.samples.iter().map(|s| s * s).sum();
        (sum / self.samples.len() as f32).sqrt()
    }
}

// --- the building blocks ---------------------------------------------------

/// White noise in `[-1, 1)`.
fn noise(rng: &mut SplitMix64, n: usize) -> Vec<f32> {
    (0..n).map(|_| rng.range_f64(-1.0, 1.0) as f32).collect()
}

/// A one-pole low-pass. `cutoff` is in hertz.
fn low_pass(input: &[f32], cutoff: f32) -> Vec<f32> {
    let a = 1.0 - (-TAU * cutoff / SAMPLE_RATE as f32).exp();
    let mut out = Vec::with_capacity(input.len());
    let mut y = 0.0f32;
    for x in input {
        y += a * (*x - y);
        out.push(y);
    }
    out
}

/// A one-pole high-pass: what is left when a low-pass is taken away.
fn high_pass(input: &[f32], cutoff: f32) -> Vec<f32> {
    let low = low_pass(input, cutoff);
    input.iter().zip(low.iter()).map(|(x, l)| x - l).collect()
}

/// A band-pass, as a low-pass and a high-pass in series. Two one-pole
/// filters are not a brick wall, and they do not need to be: a footstep's
/// "stone" is a colour, not a frequency.
fn band_pass(input: &[f32], low: f32, high: f32) -> Vec<f32> {
    high_pass(&low_pass(input, high), low)
}

/// An exponential decay envelope: `1` at the start, falling by `1/e` every
/// `tau` seconds.
fn decay(n: usize, tau: f32) -> Vec<f32> {
    (0..n)
        .map(|i| (-(i as f32 / SAMPLE_RATE as f32) / tau).exp())
        .collect()
}

/// A sine whose pitch follows `hz(t)`, with the phase accumulated so a
/// changing pitch does not click.
fn tone(n: usize, hz: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            phase += TAU * hz(t) / SAMPLE_RATE as f32;
            phase.sin()
        })
        .collect()
}

/// Multiply two signals sample by sample.
fn shape(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).collect()
}

/// Add signals of different lengths, the shorter one ending where it ends.
fn mix(layers: &[Vec<f32>]) -> Vec<f32> {
    let n = layers.iter().map(|l| l.len()).max().unwrap_or(0);
    let mut out = vec![0.0f32; n];
    for layer in layers {
        for (i, s) in layer.iter().enumerate() {
            out[i] += s;
        }
    }
    out
}

/// Scale a signal so its peak is `peak`.
fn normalise(input: &[f32], peak: f32) -> Vec<f32> {
    let current = input.iter().fold(0.0f32, |p, s| p.max(s.abs()));
    if current <= 0.0 {
        return input.to_vec();
    }
    input.iter().map(|s| s * peak / current).collect()
}

/// A fade at both ends, so a one-shot neither clicks on nor stops dead.
fn fade_edges(input: &[f32], attack: f32, release: f32) -> Vec<f32> {
    let n = input.len();
    let a = ((attack * SAMPLE_RATE as f32) as usize).min(n);
    let r = ((release * SAMPLE_RATE as f32) as usize).min(n);
    let mut out = input.to_vec();
    for (i, s) in out.iter_mut().enumerate().take(a) {
        *s *= i as f32 / a.max(1) as f32;
    }
    for (i, s) in out.iter_mut().rev().enumerate().take(r) {
        *s *= i as f32 / r.max(1) as f32;
    }
    out
}

/// Make a bed loop without a seam: the last `overlap` seconds are
/// cross-faded into the first `overlap` seconds, and the tail is dropped, so
/// the file ends exactly where it begins.
fn seamless(input: &[f32], overlap: f32) -> Vec<f32> {
    let o = (overlap * SAMPLE_RATE as f32) as usize;
    if input.len() <= o * 2 {
        return input.to_vec();
    }
    let n = input.len() - o;
    let mut out = input[..n].to_vec();
    for i in 0..o {
        let t = i as f32 / o as f32;
        // The tail fades out as the head fades in.
        out[i] = input[i] * t + input[n + i] * (1.0 - t);
    }
    out
}

fn seconds(s: f32) -> usize {
    (s * SAMPLE_RATE as f32) as usize
}

// --- the sounds ------------------------------------------------------------

/// A footstep. Every material is the same idea — a noise burst with a
/// colour and an envelope — and the differences are the whole point: a
/// person walking from the street onto a boardwalk has to *hear* the
/// boardwalk.
fn step(material: &str, variant: u64) -> Vec<f32> {
    let mut rng = SplitMix64::new(0x5EED_0000 + variant).fork(material);
    let n = seconds(0.26);
    let body = match material {
        // Stone: a hard, bright tick with a little low thud under it. The
        // thud is deliberately quiet: the first version had it at 0.6 and the
        // measured spectral centroid of a stone step came out at 1166 Hz
        // against a dirt step's 850 — a stone step that is barely brighter
        // than a dirt one is two materials the ear cannot tell apart.
        "stone" => {
            let click = shape(
                &band_pass(&noise(&mut rng, n), 1_800.0, 6_500.0),
                &decay(n, 0.030),
            );
            let thud = shape(&tone(n, |_| 95.0), &decay(n, 0.020));
            mix(&[click, shape(&thud, &vec![0.22; n])])
        }
        // Wood: a hollow knock. Two damped resonances and a click, the way
        // a boot on a boardwalk sounds.
        "wood" => {
            let low = shape(&tone(n, |_| 172.0), &decay(n, 0.055));
            let mid = shape(&tone(n, |_| 431.0), &decay(n, 0.030));
            let click = shape(
                &band_pass(&noise(&mut rng, n), 700.0, 3_000.0),
                &decay(n, 0.012),
            );
            mix(&[
                low,
                shape(&mid, &vec![0.5; n]),
                shape(&click, &vec![0.5; n]),
            ])
        }
        // Sand: a soft hiss that arrives slowly and leaves slowly. Nothing
        // hard is under it, which is what makes it sand.
        "sand" => {
            let hiss = band_pass(&noise(&mut rng, n), 1_800.0, 6_000.0);
            let envelope: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    (t * 3.0).min(1.0) * (1.0 - t).powf(1.5)
                })
                .collect();
            shape(&hiss, &envelope)
        }
        // Dirt: a dull crunch with a little low end. The default.
        _ => {
            let crunch = shape(
                &band_pass(&noise(&mut rng, n), 250.0, 1_900.0),
                &decay(n, 0.045),
            );
            let thud = shape(&tone(n, |_| 78.0), &decay(n, 0.040));
            mix(&[crunch, shape(&thud, &vec![0.7; n])])
        }
    };
    // Every step is two sounds: the heel, then the toe a moment later.
    let delay = seconds(0.055);
    let mut out = vec![0.0f32; n];
    for (i, s) in body.iter().enumerate() {
        out[i] += s;
        if i + delay < n {
            out[i + delay] += s * 0.55;
        }
    }
    normalise(&fade_edges(&out, 0.002, 0.03), 0.55)
}

/// A block breaking: a crunch made of several grains, and a thump. A single
/// burst would be a click; the grains are what make it a thing coming apart.
fn break_block(material: &str) -> Vec<f32> {
    let mut rng = SplitMix64::new(0xB4EA_0000).fork(material);
    let n = seconds(0.55);
    let (low, high, grains, thump_hz) = match material {
        "stone" => (500.0, 5_000.0, 9u32, 70.0),
        "wood" => (300.0, 2_600.0, 6, 120.0),
        "sand" => (1_200.0, 6_000.0, 14, 60.0),
        _ => (200.0, 1_800.0, 10, 65.0),
    };
    let mut out = vec![0.0f32; n];
    for _ in 0..grains {
        let start = rng.below(seconds(0.30) as u64) as usize;
        let len = seconds(0.03 + rng.next_f64() as f32 * 0.06);
        let grain = shape(
            &band_pass(&noise(&mut rng, len), low, high),
            &decay(len, 0.02),
        );
        let gain = 0.4 + rng.next_f64() as f32 * 0.6;
        for (i, s) in grain.iter().enumerate() {
            if start + i < n {
                out[start + i] += s * gain;
            }
        }
    }
    let thump = shape(&tone(n, |_| thump_hz), &decay(n, 0.07));
    let out = mix(&[out, shape(&thump, &vec![0.8; n])]);
    normalise(&fade_edges(&out, 0.001, 0.08), 0.8)
}

/// A block being set down: one short thud and a click, the opposite of a
/// break — a thing arriving, not a thing leaving.
fn place_block(material: &str) -> Vec<f32> {
    let mut rng = SplitMix64::new(0x9ACE_0000).fork(material);
    let n = seconds(0.22);
    let (hz, low, high) = match material {
        "stone" => (140.0, 900.0, 4_500.0),
        "wood" => (190.0, 500.0, 2_800.0),
        "sand" => (90.0, 1_000.0, 5_000.0),
        _ => (110.0, 300.0, 2_200.0),
    };
    let thud = shape(&tone(n, |_| hz), &decay(n, 0.045));
    let click = shape(&band_pass(&noise(&mut rng, n), low, high), &decay(n, 0.010));
    normalise(
        &fade_edges(&mix(&[thud, shape(&click, &vec![0.6; n])]), 0.001, 0.04),
        0.7,
    )
}

/// A hoof. A low thump and a clop: the thump is the weight, the clop is the
/// iron shoe on the ground.
fn hoof(variant: u64) -> Vec<f32> {
    let mut rng = SplitMix64::new(0x400F_0000 + variant);
    let n = seconds(0.20);
    let hz = 68.0 + variant as f32 * 9.0;
    let thump = shape(&tone(n, |_| hz), &decay(n, 0.05));
    let clop = shape(
        &band_pass(&noise(&mut rng, n), 900.0, 3_400.0),
        &decay(n, 0.012),
    );
    normalise(
        &fade_edges(&mix(&[thump, shape(&clop, &vec![0.55; n])]), 0.001, 0.04),
        0.75,
    )
}

/// A whinny: a pitch that climbs, hangs and falls, with a vibrato that
/// deepens as it goes — that is the whole character of the sound. The
/// harmonics and a little breath noise make it an animal and not a siren.
fn whinny() -> Vec<f32> {
    let mut rng = SplitMix64::new(0x7A11_0000);
    let n = seconds(1.5);
    let pitch = |t: f32| {
        let u = t / 1.5;
        // Up fast to a peak, then a long fall.
        let contour = if u < 0.22 {
            520.0 + 900.0 * (u / 0.22).powf(0.7)
        } else {
            1_420.0 - 950.0 * ((u - 0.22) / 0.78).powf(1.4)
        };
        let vibrato = (TAU * (11.0 + 5.0 * u) * t).sin() * (0.03 + 0.10 * u);
        contour * (1.0 + vibrato)
    };
    let fundamental = tone(n, pitch);
    let second = tone(n, |t| pitch(t) * 2.0);
    let third = tone(n, |t| pitch(t) * 3.0);
    let breath = band_pass(&noise(&mut rng, n), 1_500.0, 6_000.0);
    let envelope: Vec<f32> = (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            // A quick onset, a body, and a fall that trembles.
            let body = (u * 12.0).min(1.0) * (1.0 - u).powf(0.6);
            let tremble = 1.0 - 0.35 * u * (0.5 + 0.5 * (TAU * 17.0 * u * 1.5).sin());
            body * tremble
        })
        .collect();
    let voice = mix(&[
        fundamental,
        shape(&second, &vec![0.45; n]),
        shape(&third, &vec![0.22; n]),
        shape(&breath, &vec![0.18; n]),
    ]);
    normalise(&fade_edges(&shape(&voice, &envelope), 0.01, 0.15), 0.7)
}

/// A UI click: a wooden tick, two hundredths of a second of it. A click that
/// is a beep is a microwave; a click that is a tick is a thing you pressed.
fn ui_click() -> Vec<f32> {
    let mut rng = SplitMix64::new(0xC11C_0000);
    let n = seconds(0.07);
    let tick = shape(&tone(n, |_| 1_850.0), &decay(n, 0.010));
    let knock = shape(&tone(n, |_| 610.0), &decay(n, 0.016));
    let noise = shape(&high_pass(&noise(&mut rng, n), 2_500.0), &decay(n, 0.004));
    normalise(
        &fade_edges(
            &mix(&[
                tick,
                shape(&knock, &vec![0.6; n]),
                shape(&noise, &vec![0.3; n]),
            ]),
            0.0005,
            0.02,
        ),
        0.5,
    )
}

/// The wind bed: brown-ish noise whose colour and level drift, looped
/// without a seam. The client's gain is what rises with altitude; the file
/// itself is one wind.
fn wind() -> Vec<f32> {
    let mut rng = SplitMix64::new(0x7A1D_0000);
    let n = seconds(8.0);
    let white = noise(&mut rng, n);
    // Two bands drifting against each other: a low moan and a higher hiss.
    let low = low_pass(&white, 420.0);
    let high = band_pass(&white, 700.0, 2_400.0);
    let drift = |period: f32, phase: f32| {
        (0..n)
            .map(|i| {
                let t = i as f32 / SAMPLE_RATE as f32;
                0.55 + 0.45 * (TAU * t / period + phase).sin()
            })
            .collect::<Vec<f32>>()
    };
    let out = mix(&[
        shape(&low, &drift(8.0, 0.0)),
        shape(&high, &drift(4.0, 1.3)),
    ]);
    normalise(&seamless(&out, 0.75), 0.5)
}

/// The town bed: a quiet room tone, a sign creaking on its hinges, a hammer
/// somewhere, and a telegraph key ticking. It is sparse on purpose — a town
/// at noon is mostly quiet, and a bed that is busy all the time is a noise.
fn town() -> Vec<f32> {
    let mut rng = SplitMix64::new(0x70_0000);
    let n = seconds(10.0);
    let mut out = low_pass(&noise(&mut rng, n), 300.0);
    for s in out.iter_mut() {
        *s *= 0.25;
    }
    // A creak: a narrow resonance sliding in pitch, with a slow envelope.
    let creak = |rng: &mut SplitMix64, start: f32, base: f32| -> Vec<f32> {
        let len = seconds(0.9);
        let body = band_pass(&noise(rng, len), base, base * 1.35);
        let envelope: Vec<f32> = (0..len)
            .map(|i| {
                let u = i as f32 / len as f32;
                (u * 4.0).min(1.0) * (1.0 - u) * (0.6 + 0.4 * (TAU * 7.0 * u).sin())
            })
            .collect();
        let creak = shape(&body, &envelope);
        let at = seconds(start);
        let mut layer = vec![0.0f32; n];
        for (i, s) in creak.iter().enumerate() {
            if at + i < n {
                layer[at + i] = s * 0.9;
            }
        }
        layer
    };
    // A hammer: the wood knock from the footstep, quieter and further off.
    let hammer = |rng: &mut SplitMix64, start: f32| -> Vec<f32> {
        let len = seconds(0.25);
        let knock = mix(&[
            shape(&tone(len, |_| 210.0), &decay(len, 0.05)),
            shape(
                &band_pass(&noise(rng, len), 600.0, 2_400.0),
                &decay(len, 0.015),
            ),
        ]);
        let at = seconds(start);
        let mut layer = vec![0.0f32; n];
        for (i, s) in knock.iter().enumerate() {
            if at + i < n {
                layer[at + i] = s * 0.35;
            }
        }
        layer
    };
    // A telegraph key: three ticks, the rhythm of a letter.
    let telegraph = |rng: &mut SplitMix64, start: f32| -> Vec<f32> {
        let mut layer = vec![0.0f32; n];
        for k in 0..3 {
            let len = seconds(0.05);
            let tick = shape(&tone(len, |_| 2_400.0), &decay(len, 0.008));
            let at = seconds(start + k as f32 * 0.16);
            for (i, s) in tick.iter().enumerate() {
                if at + i < n {
                    layer[at + i] += s * 0.18;
                }
            }
        }
        let _ = rng;
        layer
    };
    let mut rng_a = rng.fork("creaks");
    let mut rng_b = rng.fork("hammers");
    let mut rng_c = rng.fork("telegraph");
    let layers = vec![
        out,
        creak(&mut rng_a, 1.2, 620.0),
        creak(&mut rng_a, 5.6, 540.0),
        hammer(&mut rng_b, 3.0),
        hammer(&mut rng_b, 3.5),
        hammer(&mut rng_b, 7.4),
        telegraph(&mut rng_c, 8.4),
    ];
    normalise(&seamless(&mix(&layers), 0.75), 0.45)
}

/// A revolver: a crack, a body, a boom and two echoes off the mesa. The
/// crack is over in a hundredth of a second; the tail is what makes it a
/// gunshot in a canyon rather than a door slamming.
fn gunshot() -> Vec<f32> {
    let mut rng = SplitMix64::new(0x6A17_0000);
    let n = seconds(1.3);
    let crack = shape(&high_pass(&noise(&mut rng, n), 1_800.0), &decay(n, 0.012));
    let body = shape(&low_pass(&noise(&mut rng, n), 1_100.0), &decay(n, 0.11));
    let boom = shape(&tone(n, |_| 58.0), &decay(n, 0.16));
    let dry = mix(&[
        shape(&crack, &vec![1.0; n]),
        shape(&body, &vec![0.8; n]),
        shape(&boom, &vec![0.9; n]),
    ]);
    let mut out = dry.clone();
    // The echoes: the same shot, later, duller and quieter.
    for (delay, gain, cutoff) in [(0.19f32, 0.34f32, 900.0f32), (0.41, 0.18, 500.0)] {
        let echo = low_pass(&dry, cutoff);
        let at = seconds(delay);
        for i in 0..n {
            if at + i < n {
                out[at + i] += echo[i] * gain;
            }
        }
    }
    normalise(&fade_edges(&out, 0.0005, 0.25), 0.9)
}

/// A hinge's complaint (D112, roadmap F6): the dry creak of a saloon door's
/// pin, short enough to sit under a flap and dry enough to read as wood on
/// iron. Stick-slip: the pitch climbs as the leaf speeds away from the stop
/// and the grit rides on top of it, broken into a few slips — a creak that
/// is one clean tone is a whistle, and a door does not whistle. The client
/// scales this by the leaf's angular speed: a nudge is a whisper, a shove is
/// a flap (D112's level-tracks-speed rule).
fn door_squeak() -> Vec<f32> {
    let mut rng = SplitMix64::new(0xD011_0000);
    let n = seconds(0.24);
    // The pitch climbs through the creak: the leaf accelerates away from the
    // stop, and the hinge answers with a rising complaint.
    let pitch = |t: f32| 240.0 + 340.0 * (t / 0.24);
    let voice = tone(n, pitch);
    let octave = tone(n, |t| pitch(t) * 2.01);
    let grit = band_pass(&noise(&mut rng, n), 700.0, 2_800.0);
    // Stick-slip: the amplitude is broken into slips, several per creak.
    let slips: Vec<f32> = (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let env = (u * 8.0).min(1.0) * (1.0 - u).powf(0.7);
            let slip = 0.6 + 0.4 * (TAU * 45.0 * u).sin().abs();
            env * slip
        })
        .collect();
    let voice = mix(&[
        voice,
        shape(&octave, &vec![0.35; n]),
        shape(&grit, &vec![0.5; n]),
    ]);
    normalise(&fade_edges(&shape(&voice, &slips), 0.008, 0.06), 0.5)
}

/// Landing: a thud with a little grit, and nothing else.
fn land() -> Vec<f32> {
    let mut rng = SplitMix64::new(0x1A4D_0000);
    let n = seconds(0.24);
    let thud = shape(&tone(n, |_| 84.0), &decay(n, 0.06));
    let grit = shape(
        &band_pass(&noise(&mut rng, n), 300.0, 2_200.0),
        &decay(n, 0.03),
    );
    normalise(
        &fade_edges(&mix(&[thud, shape(&grit, &vec![0.6; n])]), 0.001, 0.05),
        0.7,
    )
}

/// Every sound the game has, in a fixed order. A name is a pure function of
/// the samples, so this list *is* the sound table.
pub fn all() -> Vec<Sound> {
    let mut out = Vec::new();
    for material in ["dirt", "stone", "wood", "sand"] {
        for variant in 1..=3 {
            out.push(Sound {
                name: format!("step_{material}_{variant}"),
                kind: "step",
                looping: false,
                samples: step(material, variant),
            });
        }
    }
    for material in ["dirt", "stone", "wood", "sand"] {
        out.push(Sound {
            name: format!("break_{material}"),
            kind: "break",
            looping: false,
            samples: break_block(material),
        });
        out.push(Sound {
            name: format!("place_{material}"),
            kind: "place",
            looping: false,
            samples: place_block(material),
        });
    }
    for variant in 1..=3 {
        out.push(Sound {
            name: format!("hoof_{variant}"),
            kind: "hoof",
            looping: false,
            samples: hoof(variant),
        });
    }
    out.push(Sound {
        name: "whinny".to_string(),
        kind: "whinny",
        looping: false,
        samples: whinny(),
    });
    out.push(Sound {
        name: "ui_click".to_string(),
        kind: "ui",
        looping: false,
        samples: ui_click(),
    });
    out.push(Sound {
        name: "land".to_string(),
        kind: "oneshot",
        looping: false,
        samples: land(),
    });
    out.push(Sound {
        name: "gunshot".to_string(),
        kind: "oneshot",
        looping: false,
        samples: gunshot(),
    });
    out.push(Sound {
        name: "door_squeak".to_string(),
        kind: "oneshot",
        looping: false,
        samples: door_squeak(),
    });
    out.push(Sound {
        name: "wind".to_string(),
        kind: "bed",
        looping: true,
        samples: wind(),
    });
    out.push(Sound {
        name: "town".to_string(),
        kind: "bed",
        looping: true,
        samples: town(),
    });
    out
}

/// Write one sound as a 16-bit mono WAV.
pub fn wav(sound: &Sound) -> Vec<u8> {
    let data: Vec<u8> = sound
        .samples
        .iter()
        .map(|s| {
            let clamped = s.clamp(-1.0, 1.0);
            (clamped * i16::MAX as f32) as i16
        })
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    // PCM, one channel, the sample rate, byte rate, block align, bits.
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    out
}

/// The manifest the server serves and the client reads: what each sound is
/// called, where it is, and what it is for. The client decides nothing about
/// which file is which (D24).
pub fn manifest_json(sounds: &[Sound]) -> String {
    let list: Vec<serde_json::Value> = sounds
        .iter()
        .map(|s| {
            serde_json::json!({
                "name": s.name,
                "file": format!("{}.wav", s.name),
                "kind": s.kind,
                "loop": s.looping,
                "seconds": s.seconds(),
                "sample_rate": SAMPLE_RATE,
            })
        })
        .collect();
    serde_json::json!({ "sounds": list }).to_string()
}

/// Write every sound and the manifest, and report what was measured. The
/// checks are the pipeline's, not a person's: a sound that clips, is silent,
/// or has a seam in its loop is refused rather than shipped (D18's rule,
/// applied to the ear).
pub fn write_all(out: &Path) -> Result<Vec<Sound>, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let sounds = all();
    for sound in &sounds {
        let why = check(sound);
        if let Some(why) = why {
            return Err(format!("{}: {why}", sound.name));
        }
        let path = out.join(format!("{}.wav", sound.name));
        std::fs::write(&path, wav(sound))
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    std::fs::write(out.join("sounds.json"), manifest_json(&sounds))
        .map_err(|e| format!("cannot write the manifest: {e}"))?;
    Ok(sounds)
}

/// Why a sound may not ship, if it may not.
pub fn check(sound: &Sound) -> Option<String> {
    let peak = sound.peak();
    if peak > 0.99 {
        return Some(format!("it clips: peak {peak:.3}"));
    }
    if peak < 0.05 {
        return Some(format!("it is silent: peak {peak:.3}"));
    }
    let rms = sound.rms();
    if rms < 0.01 {
        return Some(format!("it is nearly silent: rms {rms:.4}"));
    }
    let mean: f32 = sound.samples.iter().sum::<f32>() / sound.samples.len() as f32;
    if mean.abs() > 0.02 {
        return Some(format!("it has a DC offset of {mean:.4}"));
    }
    if sound.looping {
        // A loop whose ends do not meet is a click every time round.
        let first = sound.samples[0];
        let last = sound.samples[sound.samples.len() - 1];
        let step = (first - last).abs();
        let typical = sound
            .samples
            .windows(2)
            .map(|w| (w[0] - w[1]).abs())
            .fold(0.0f32, f32::max);
        if step > typical.max(0.02) {
            return Some(format!(
                "the loop has a seam: the last sample is {step:.4} from the first, \
                 against a largest step of {typical:.4} inside it"
            ));
        }
    }
    if sound.seconds() < 0.03 {
        return Some(format!("it is only {:.3} seconds long", sound.seconds()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_passes_its_own_checks() {
        for sound in all() {
            assert_eq!(check(&sound), None, "{}", sound.name);
        }
    }

    #[test]
    fn the_sounds_are_reproducible() {
        // Two generations, byte for byte. A pipeline that is only usually
        // reproducible cannot be diffed in CI.
        let first: Vec<Vec<u8>> = all().iter().map(wav).collect();
        let second: Vec<Vec<u8>> = all().iter().map(wav).collect();
        assert_eq!(first, second);
    }

    #[test]
    fn every_material_has_footsteps_break_and_place() {
        let sounds = all();
        let names: Vec<&str> = sounds.iter().map(|s| s.name.as_str()).collect();
        for material in ["dirt", "stone", "wood", "sand"] {
            for variant in 1..=3 {
                let name = format!("step_{material}_{variant}");
                assert!(names.contains(&name.as_str()), "no {name}");
            }
            assert!(names.contains(&format!("break_{material}").as_str()));
            assert!(names.contains(&format!("place_{material}").as_str()));
        }
    }

    #[test]
    fn the_three_variants_of_a_step_are_not_the_same_sound() {
        // Variety is the point of having three: a footstep that repeats
        // exactly is a machine gun.
        let sounds = all();
        let steps: Vec<&Sound> = sounds
            .iter()
            .filter(|s| s.name.starts_with("step_stone"))
            .collect();
        assert_eq!(steps.len(), 3);
        assert_ne!(steps[0].samples, steps[1].samples);
        assert_ne!(steps[1].samples, steps[2].samples);
    }

    /// The spectral centroid of a sound, in hertz: the mean frequency of its
    /// power, which is what "bright" means. A naive DFT over the whole file —
    /// a footstep is a few thousand samples, so this costs nothing and it
    /// measures the *file* rather than the recipe that made it.
    fn centroid(samples: &[f32]) -> f32 {
        let n = samples.len();
        let mut weighted = 0.0f64;
        let mut total = 0.0f64;
        for k in 1..n / 2 {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            let w = TAU as f64 * k as f64 / n as f64;
            for (i, s) in samples.iter().enumerate() {
                re += *s as f64 * (w * i as f64).cos();
                im -= *s as f64 * (w * i as f64).sin();
            }
            let power = re * re + im * im;
            let hz = k as f64 * SAMPLE_RATE as f64 / n as f64;
            weighted += power * hz;
            total += power;
        }
        (weighted / total.max(1e-12)) as f32
    }

    #[test]
    fn the_materials_sound_different() {
        // The brief's requirement is that a footstep varies by material, so
        // the difference has to be measurable in the file and not merely
        // asserted about the recipe. (The first version of this test used the
        // mean difference between neighbouring samples, which is a brightness
        // proxy that a short envelope drags down — it called the stone step
        // duller than the dirt one, which is false.)
        let sounds = all();
        let centroid_of = |name: &str| {
            let sound = sounds.iter().find(|s| s.name == name).expect(name);
            centroid(&sound.samples)
        };
        let stone = centroid_of("step_stone_1");
        let dirt = centroid_of("step_dirt_1");
        let sand = centroid_of("step_sand_1");
        let wood = centroid_of("step_wood_1");
        println!(
            "step centroids: stone {stone:.0} Hz, sand {sand:.0} Hz, \
             wood {wood:.0} Hz, dirt {dirt:.0} Hz"
        );
        assert!(
            stone > dirt * 1.5,
            "a stone step ({stone:.0} Hz) is not brighter than a dirt one ({dirt:.0} Hz)"
        );
        assert!(
            sand > dirt,
            "a sand step ({sand:.0} Hz) is not brighter than a dirt one ({dirt:.0} Hz)"
        );
        assert!(
            wood < stone,
            "a wooden step ({wood:.0} Hz) is brighter than a stone one ({stone:.0} Hz)"
        );
    }

    #[test]
    fn the_beds_loop_without_a_seam() {
        // The seam is measured against the file's own largest step: a bed
        // with a 2 kHz band in it steps by a tenth between neighbouring
        // samples all the way through, and a loop point that steps by less
        // than that is not a click. (The first version of this test compared
        // the seam with a fixed 0.08 and failed a loop that was fine.)
        for sound in all().iter().filter(|s| s.looping) {
            let first = sound.samples[0];
            let last = sound.samples[sound.samples.len() - 1];
            let seam = (first - last).abs();
            let largest = sound
                .samples
                .windows(2)
                .map(|w| (w[0] - w[1]).abs())
                .fold(0.0f32, f32::max);
            assert!(
                seam <= largest,
                "{} jumps {seam:.3} at the loop point against a largest \
                 step of {largest:.3} inside it",
                sound.name
            );
            assert_eq!(check(sound), None, "{}", sound.name);
        }
    }

    #[test]
    fn a_wav_is_a_wav() {
        let sound = &all()[0];
        let bytes = wav(sound);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[12..16], b"fmt ");
        assert_eq!(u16::from_le_bytes([bytes[20], bytes[21]]), 1, "PCM");
        assert_eq!(u16::from_le_bytes([bytes[22], bytes[23]]), 1, "mono");
        assert_eq!(
            u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]),
            SAMPLE_RATE
        );
        assert_eq!(u16::from_le_bytes([bytes[34], bytes[35]]), 16, "bits");
        let data = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]) as usize;
        assert_eq!(data, sound.samples.len() * 2);
        assert_eq!(bytes.len(), 44 + data);
    }

    #[test]
    fn the_manifest_names_every_file() {
        let sounds = all();
        let manifest: serde_json::Value =
            serde_json::from_str(&manifest_json(&sounds)).expect("the manifest is JSON");
        let list = manifest["sounds"].as_array().expect("a list");
        assert_eq!(list.len(), sounds.len());
        for (entry, sound) in list.iter().zip(sounds.iter()) {
            assert_eq!(entry["name"], sound.name);
            assert_eq!(entry["file"], format!("{}.wav", sound.name));
            assert_eq!(entry["loop"], sound.looping);
        }
    }

    #[test]
    fn a_clipping_sound_is_refused() {
        let mut sound = Sound {
            name: "bad".to_string(),
            kind: "oneshot",
            looping: false,
            samples: vec![1.5; 2205],
        };
        assert!(check(&sound).is_some());
        sound.samples = vec![0.0; 2205];
        assert!(check(&sound).is_some());
    }

    #[test]
    fn a_loop_with_a_seam_is_refused() {
        let sound = Sound {
            name: "bad".to_string(),
            kind: "bed",
            looping: true,
            samples: (0..4410)
                .map(|i| if i < 100 { 0.3 } else { 0.1 * (i as f32).sin() })
                .collect(),
        };
        assert!(check(&sound).is_some(), "a jump at the loop point shipped");
    }
}
