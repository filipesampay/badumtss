//! Processa um WAV mono 16-bit com os efeitos de voz e grava as versões.
//! Uso: cargo run --example voice_demo -- entrada.wav pasta_saida

use sfx_board_lib::dsp::{VoiceFx, VoiceMode, VoiceParams};

fn read_wav(path: &str) -> (Vec<f32>, u32) {
    let b = std::fs::read(path).expect("ler wav");
    let rate = u32::from_le_bytes(b[24..28].try_into().unwrap());
    let ch = u16::from_le_bytes(b[22..24].try_into().unwrap()) as usize;
    let data = b.windows(4).position(|w| w == b"data").expect("chunk data") + 8;
    let s: Vec<f32> = b[data..]
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
        .collect();
    (s.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect(), rate)
}

fn write_wav(path: &str, s: &[f32], rate: u32) {
    let mut out = Vec::with_capacity(44 + s.len() * 2);
    let len = (s.len() * 2) as u32;
    out.extend(b"RIFF");
    out.extend((36 + len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(len.to_le_bytes());
    for v in s {
        out.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, out).expect("gravar wav");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (input, rate) = read_wav(&args[1]);
    let dir = &args[2];
    for (mode, name) in [(VoiceMode::Robot, "robo"), (VoiceMode::Female, "feminina")] {
        let mut fx = VoiceFx::new(rate);
        let mut buf = input.clone();
        for chunk in buf.chunks_mut(512) {
            fx.process(chunk, mode, &VoiceParams::default());
        }
        let p = format!("{dir}/voz-{name}.wav");
        write_wav(&p, &buf, rate);
        println!("{p}");
    }
}
