//! Renders "Drift", the game's ambient soundtrack: a 64-second loop of slow
//! pad chords over a sub bass, scattered bell tones with ping-pong echoes,
//! a breath of cosmic wind and a long reverb.
//!
//! Everything is synthesized from oscillators and noise, so the result is
//! free of third-party rights. The loop is seamless: notes and effect tails
//! that run past the end wrap around to the start.
//!
//! usage: soundtrack <out.wav>

use std::{
    env,
    f32::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
};

const RATE: usize = 44_100;
/// Seconds per chord.
const CHORD: f32 = 16.0;

/// Bass note, then pad notes, as MIDI numbers.
const PROGRESSION: [(u8, [u8; 5]); 4] = [
    (45, [57, 60, 64, 67, 71]), // Am9
    (41, [53, 57, 60, 64, 71]), // Fmaj7#11
    (48, [60, 64, 67, 71, 74]), // Cmaj9
    (43, [55, 59, 62, 66, 69]), // Gmaj9
];

fn main() {
    let out = env::args().nth(1).expect("usage: soundtrack <out.wav>");
    let len = (CHORD * PROGRESSION.len() as f32) as usize * RATE;
    let mut rng = Rng(0x5eed_d1f7);

    let mut dry = Stereo::new(len);
    let mut bells = Stereo::new(len);
    pads_and_bass(&mut dry);
    scatter_bells(&mut bells, &mut rng);
    wind(&mut dry, &mut rng);

    // Effects run over two passes of the loop; the second pass already
    // carries the tails of the first, so it loops without a seam.
    let echoed = ping_pong(&bells, 0.75, 0.45);
    let mut mix = Stereo::new(len);
    for i in 0..len {
        mix.l[i] = dry.l[i] + bells.l[i] + echoed.l[i] * 0.6;
        mix.r[i] = dry.r[i] + bells.r[i] + echoed.r[i] * 0.6;
    }
    let wet = reverb(&mix);
    for i in 0..len {
        mix.l[i] = mix.l[i] * 0.75 + wet.l[i] * 0.5;
        mix.r[i] = mix.r[i] * 0.75 + wet.r[i] * 0.5;
    }

    mix.normalize(0.8);
    write_wav(&out, &mix).expect("write the WAV file");
    eprintln!("wrote {out} ({:.0} s)", len as f32 / RATE as f32);
}

/// Pad chords (detuned saws through a breathing low-pass) and a sine sub
/// bass, each chord swelling in and fading out across its neighbours.
fn pads_and_bass(out: &mut Stereo) {
    let len = out.len();
    let chord_len = (CHORD * RATE as f32) as usize;
    let attack = 5.0;
    let release = 6.0;
    for (index, (bass, pad)) in PROGRESSION.iter().enumerate() {
        let start = index * chord_len;
        let span = chord_len + (release * RATE as f32) as usize;
        let envelope = |t: f32| {
            let rise = (t / attack).min(1.0);
            let fall = if t > CHORD {
                (1.0 - (t - CHORD) / release).max(0.0)
            } else {
                1.0
            };
            let s = rise * fall;
            s * s * (3.0 - 2.0 * s)
        };

        for (voice, &note) in pad.iter().enumerate() {
            let freq = midi(note);
            // Three saws: centre, and detuned to each side.
            let detune = [(0.0, 0.5), (-7.0, 0.15), (7.0, 0.85)];
            let mut phases = [0.0f32; 3];
            let mut filter = [0.0f32; 3];
            for n in 0..span {
                let t = n as f32 / RATE as f32;
                let at = (start + n) % len;
                let global = at as f32 / RATE as f32;
                // The filter opens and closes over the whole loop.
                let cutoff = 700.0
                    + 900.0 * (0.5 - 0.5 * (TAU * global / 64.0).cos())
                    + 150.0 * voice as f32;
                let k = 1.0 - (-TAU * cutoff / RATE as f32).exp();
                let gain = envelope(t) * 0.035;
                for (j, &(cents, pan)) in detune.iter().enumerate() {
                    let f = freq * 2f32.powf(cents / 1200.0);
                    phases[j] = (phases[j] + f / RATE as f32).fract();
                    let saw = 2.0 * phases[j] - 1.0;
                    filter[j] += k * (saw - filter[j]);
                    out.add(at, filter[j] * gain, pan);
                }
            }
        }

        let freq = midi(*bass);
        for n in 0..span {
            let t = n as f32 / RATE as f32;
            let at = (start + n) % len;
            let phase = TAU * freq * t;
            let sample = (phase.sin() + 0.25 * (2.0 * phase).sin()) * envelope(t) * 0.11;
            out.add(at, sample, 0.5);
        }
    }
}

/// Soft bell tones on chord notes an octave up, placed sparsely on a slow
/// grid, each panned somewhere in the field.
fn scatter_bells(out: &mut Stereo, rng: &mut Rng) {
    let len = out.len();
    let step = 0.5;
    let steps = (len as f32 / RATE as f32 / step) as usize;
    let decay = 1.6;
    let span = (decay * 5.0 * RATE as f32) as usize;
    for s in 0..steps {
        // Denser in the middle of each chord, sparse at the changes.
        let in_chord = (s as f32 * step) % CHORD / CHORD;
        let chance = 0.12 + 0.22 * (in_chord * std::f32::consts::PI).sin();
        if rng.next() > chance {
            continue;
        }
        let chord = (s as f32 * step / CHORD) as usize % PROGRESSION.len();
        let pad = PROGRESSION[chord].1;
        let note = pad[(rng.next() * pad.len() as f32) as usize % pad.len()] + 12;
        let freq = midi(note);
        let pan = 0.15 + 0.7 * rng.next();
        let gain = 0.035 + 0.025 * rng.next();
        let start = (s as f32 * step * RATE as f32) as usize;
        for n in 0..span {
            let t = n as f32 / RATE as f32;
            let env = (-t / decay).exp() * (t * 400.0).min(1.0);
            // A sine with a quieter inharmonic partial: glassy, not plucked.
            let tone =
                (TAU * freq * t).sin() + 0.3 * (TAU * freq * 2.76 * t).sin() * (-t * 2.5).exp();
            out.add((start + n) % len, tone * env * gain, pan);
        }
    }
}

/// Filtered noise swelling and ebbing, like wind across the hull.
fn wind(out: &mut Stereo, rng: &mut Rng) {
    let len = out.len();
    let (mut low_l, mut low_r, mut lower_l, mut lower_r) = (0.0, 0.0, 0.0, 0.0);
    let k = 1.0 - (-TAU * 500.0 / RATE as f32).exp();
    let k2 = 1.0 - (-TAU * 120.0 / RATE as f32).exp();
    // Run once to settle the filters, then write, so the loop point is smooth.
    for pass in 0..2 {
        for i in 0..len {
            let t = i as f32 / RATE as f32;
            let swell = 0.5 - 0.5 * (TAU * t / 32.0).cos();
            low_l += k * (rng.signed() - low_l);
            low_r += k * (rng.signed() - low_r);
            lower_l += k2 * (rng.signed() - lower_l);
            lower_r += k2 * (rng.signed() - lower_r);
            if pass == 1 {
                let gain = 0.05 * (0.3 + 0.7 * swell);
                out.l[i] += (low_l - lower_l) * gain;
                out.r[i] += (low_r - lower_r) * gain;
            }
        }
    }
}

/// A ping-pong echo, run over two passes of the circular input.
fn ping_pong(input: &Stereo, seconds: f32, feedback: f32) -> Stereo {
    let len = input.len();
    let delay = (seconds * RATE as f32) as usize;
    let mut line_l = vec![0.0f32; delay];
    let mut line_r = vec![0.0f32; delay];
    let mut out = Stereo::new(len);
    let mut pos = 0;
    for pass in 0..2 {
        for i in 0..len {
            let (dl, dr) = (line_l[pos], line_r[pos]);
            // Each side feeds the other, so echoes bounce across.
            line_l[pos] = input.l[i] + dr * feedback;
            line_r[pos] = input.r[i] * 0.3 + dl * feedback;
            pos = (pos + 1) % delay;
            if pass == 1 {
                out.l[i] = dl;
                out.r[i] = dr;
            }
        }
    }
    out
}

/// A Schroeder reverb (parallel combs into series all-passes) per channel,
/// with slightly different tunings left and right for width.
fn reverb(input: &Stereo) -> Stereo {
    let process = |signal: &[f32], spread: usize| {
        let len = signal.len();
        let combs = [1557, 1617, 1491, 1422, 1277, 1356].map(|d| (d + spread) * 2);
        let mut comb_lines: Vec<Vec<f32>> = combs.iter().map(|&d| vec![0.0; d]).collect();
        let mut comb_pos = vec![0usize; combs.len()];
        let mut comb_damp = vec![0.0f32; combs.len()];
        let allpasses = [556, 441, 341].map(|d| (d + spread) * 2);
        let mut ap_lines: Vec<Vec<f32>> = allpasses.iter().map(|&d| vec![0.0; d]).collect();
        let mut ap_pos = vec![0usize; allpasses.len()];
        let mut out = vec![0.0f32; len];
        for pass in 0..2 {
            for i in 0..len {
                let x = signal[i] * 0.15;
                let mut acc = 0.0;
                for c in 0..combs.len() {
                    let y = comb_lines[c][comb_pos[c]];
                    comb_damp[c] = y * 0.6 + comb_damp[c] * 0.4;
                    comb_lines[c][comb_pos[c]] = x + comb_damp[c] * 0.88;
                    comb_pos[c] = (comb_pos[c] + 1) % combs[c];
                    acc += y;
                }
                for a in 0..allpasses.len() {
                    let buffered = ap_lines[a][ap_pos[a]];
                    ap_lines[a][ap_pos[a]] = acc + buffered * 0.5;
                    acc = buffered - acc;
                    ap_pos[a] = (ap_pos[a] + 1) % allpasses[a];
                }
                if pass == 1 {
                    out[i] = acc;
                }
            }
        }
        out
    };
    Stereo {
        l: process(&input.l, 0),
        r: process(&input.r, 23),
    }
}

fn midi(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

struct Stereo {
    l: Vec<f32>,
    r: Vec<f32>,
}

impl Stereo {
    fn new(len: usize) -> Self {
        Stereo {
            l: vec![0.0; len],
            r: vec![0.0; len],
        }
    }

    fn len(&self) -> usize {
        self.l.len()
    }

    /// Adds a sample with an equal-power pan (0 left, 1 right).
    fn add(&mut self, at: usize, sample: f32, pan: f32) {
        let angle = pan.clamp(0.0, 1.0) * TAU / 4.0;
        self.l[at] += sample * angle.cos();
        self.r[at] += sample * angle.sin();
    }

    fn normalize(&mut self, peak: f32) {
        let max = self
            .l
            .iter()
            .chain(&self.r)
            .fold(0.0f32, |m, s| m.max(s.abs()));
        if max > 0.0 {
            let gain = peak / max;
            self.l
                .iter_mut()
                .chain(self.r.iter_mut())
                .for_each(|s| *s *= gain);
        }
    }
}

/// A small deterministic generator, so every render is identical.
struct Rng(u32);

impl Rng {
    /// Uniform in `0..1`.
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }

    /// Uniform in `-1..1`.
    fn signed(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

fn write_wav(path: &str, audio: &Stereo) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    let frames = audio.len() as u32;
    let data_len = frames * 4;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_len).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?; // PCM
    file.write_all(&2u16.to_le_bytes())?; // stereo
    file.write_all(&(RATE as u32).to_le_bytes())?;
    file.write_all(&(RATE as u32 * 4).to_le_bytes())?;
    file.write_all(&4u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;
    for i in 0..audio.len() {
        for s in [audio.l[i], audio.r[i]] {
            file.write_all(&((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes())?;
        }
    }
    file.flush()
}
