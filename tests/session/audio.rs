//! Check register writes separately from device-rate output so timing and synthesis failures can be distinguished.

use super::*;

#[test]
fn chip_waveform() {
    assert_eq!(
        include_bytes!("../fixtures/alternate-chip-state.bin"),
        include_bytes!("../../assets/chip-state.bin")
    );
    for prefix in ["tests/fixtures/", "tests/fixtures/alternate-"] {
        let pcm = std::fs::read(format!("{prefix}reference.f32")).unwrap();
        let trace = std::fs::read_to_string(format!("{prefix}audio.csv")).unwrap();
        let mut chip = Chip::gameplay_start();
        let mut pos = 0;
        for row in trace.lines() {
            let fields: Vec<_> = row.split(',').collect();
            let end = fields[2].parse::<usize>().unwrap();
            while pos < end {
                let expected = f32::from_le_bytes(pcm[pos * 4..pos * 4 + 4].try_into().unwrap());
                assert_eq!(chip.sample(), expected, "{prefix} sample {pos}");
                pos += 1;
            }
            if fields[0] == "write" {
                chip.write(fields[3].parse().unwrap());
            }
        }
        assert_eq!(pos * 4, pcm.len());
    }
}

#[test]
fn mos_timing() {
    let mut synth = Synth::new();

    let mut events = Vec::new();
    let mut expected = Vec::new();
    for row in include_str!("../fixtures/audio.csv").lines() {
        let fields: Vec<_> = row.split(',').collect();
        let end = fields[2].parse::<u64>().unwrap();
        while synth.clock < end + 1600 {
            if synth.clock.is_multiple_of(SERVICE) {
                synth.service();
                events.extend(synth.pending.iter().map(|(t, b)| (t - 1600, *b)));
                while let Some((_, b)) = synth.pending.pop_front() {
                    synth.chip.write(b);
                }
            }
            synth.clock += 1;
        }
        if fields[0] == "sound" {
            let [channel, _, envelope, _, pitch, _, duration, _] =
                include_bytes!("../fixtures/sounds.bin").as_chunks::<8>().0
                    [fields[3].parse::<usize>().unwrap()];
            synth.enqueue(Note {
                channel,
                envelope,
                pitch,
                duration,
            });
        }
        if fields[0] == "write" {
            expected.push((end, fields[3].parse::<u8>().unwrap()));
        }
    }
    let mut worst = 0;
    for (i, (a, b)) in events.iter().zip(&expected).enumerate() {
        assert_eq!(a.1, b.1, "event {i} {a:?} {b:?}");
        worst = worst.max(a.0.abs_diff(b.0));
    }
    assert_eq!(events.len(), expected.len());
    println!("maximum timing error {worst} samples");
    assert!(worst <= 150);
}

#[test]
fn native_sound_timing() {
    check_native(false);
}
#[test]
fn independent_replay() {
    check_native(true);
}
/// Compare the selected recording at supported test rates against native note scheduling.
fn check_native(alternate: bool) {
    let prefix = if alternate {
        "tests/fixtures/alternate-"
    } else {
        "tests/fixtures/"
    };
    let trace = std::fs::read_to_string(format!("{prefix}audio.csv")).unwrap();
    let frames = std::fs::read(format!("{prefix}game.bin")).unwrap();
    let times: Vec<_> = trace
        .lines()
        .filter(|l| l.starts_with("tick,"))
        .map(|l| l.split(',').nth(2).unwrap().parse::<u64>().unwrap())
        .collect();
    assert_eq!(times.len(), if alternate { 240 } else { 356 });
    let mut max_tick = 0;

    let mut game = rustyegg::game::Game::boot();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    let mut output = Output::new(500000);
    let mut scheduled = vec![];
    let mut time = 0u64;
    for _ in 0..1000 {
        let key = if alternate {
            [2, 18, 1, 9, 17, 1, 4, 2][(game.ticks - 1) / 30]
        } else {
            match game.ticks {
                0..35 => 1,
                35..55 => 17,
                55..90 => 2,
                90..150 => 10,
                150..240 => 1,
                _ => 10,
            }
        };
        game.keys.clear();
        for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if key & (1 << j) != 0 {
                game.keys.push(k);
            }
        }
        let last_tick = game.ticks;
        game.step();
        for event in game.sounds.drain(..) {
            scheduled.push((time + u64::from(event.offset_ms), event.note));
            output.schedule(time + u64::from(event.offset_ms), event.note);
        }
        time += u64::from(game.step_ms);
        if game.ticks > last_tick {
            let tick = game.ticks - 1;
            max_tick = max_tick.max((time * 500).abs_diff(times[tick]));
            if alternate {
                let start = tick * 21584 + 1104;
                assert!(
                    game.screen()[..] == frames[start..start + 20480],
                    "screen at {tick}"
                );
            }
        }
        if game.ticks == times.len() {
            break;
        }
    }
    let pcm = std::fs::read(format!("{prefix}reference.f32")).unwrap();
    let mut squared = 0.;
    let mut power = 0.;
    let mut output_power = 0.;
    for b in pcm.as_chunks::<4>().0 {
        let expected = f64::from(f32::from_le_bytes(*b));
        let actual = f64::from(output.sample());
        squared += (actual - expected).powi(2);
        power += expected * expected;
        output_power += actual * actual;
    }
    let events: Vec<_> = output
        .synth
        .emitted
        .into_iter()
        .map(|(t, b)| (t - 1600, b))
        .collect();
    let mut worst = 0;
    for (i, line) in trace
        .lines()
        .filter(|s| s.starts_with("write,"))
        .enumerate()
    {
        let fields: Vec<_> = line.split(',').collect();
        let sample = fields[2].parse::<u64>().unwrap();
        let value = fields[3].parse::<u8>().unwrap();
        assert_eq!(
            events[i].1, value,
            "event {i} expected at {sample} got {:?}",
            events[i]
        );
        let diff = events[i].0.abs_diff(sample);
        if diff > 150 {
            println!("event {i} diff {diff}");
        }
        worst = worst.max(diff);
    }
    println!("max_tick {max_tick}");
    assert_eq!(
        events.len(),
        trace.lines().filter(|l| l.starts_with("write,")).count()
    );
    assert!(max_tick < 1500);
    let gain_db = 10. * (output_power / power).log10();
    println!("RMS level difference {gain_db} dB");
    assert!(gain_db.abs() < 0.01);
    assert!(squared / power < 0.30);
    for rate in [44100u32, 48000, 96000] {
        let mut device = Output::new(rate);
        for &(ms, note) in &scheduled {
            device.schedule(ms, note);
        }
        let mut ref_energy = 0.;
        let mut actual_energy = 0.;
        let mut difference = 0.;
        let frames = (pcm.len() / 4) as u64 * u64::from(rate) / 500000;
        let mut previous = 0;
        for frame in 1..=frames {
            let end = (frame * 500000).div_ceil(u64::from(rate)) as usize;
            let sum: f64 = pcm[previous * 4..end * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f64::from(f32::from_le_bytes(*b)))
                .sum();
            let reference = sum / (end - previous) as f64;
            let value = f64::from(device.sample());
            previous = end;
            ref_energy += reference * reference;
            actual_energy += value * value;
            difference += (value - reference).powi(2);
        }
        let level = 10. * (actual_energy / ref_energy).log10();
        let error = (difference / frames as f64).sqrt();
        println!("{prefix} {rate} Hz, RMS error {error:.6}, gain {level:.5} dB");
        assert!(level.abs() < 0.01 && error < 0.025);
    }
    println!(
        "native worst {worst} RMS {} signal {} normalized {}",
        (squared / (pcm.len() / 4) as f64).sqrt(),
        (power / (pcm.len() / 4) as f64).sqrt(),
        (squared / power).sqrt()
    );
    assert!(worst <= 150);
}

#[test]
fn generated_intro_preserves_every_playable_sample() {
    let source = include_bytes!("../../assets/intro.pcm");
    let mut mixer = Mixer::new(24000);
    for (i, &byte) in source[..1192 * 480].iter().enumerate() {
        assert_eq!(mixer.sample(), byte as i8 as f32 / 128., "intro sample {i}");
    }
    assert_eq!(mixer.sample(), 0.);
}
