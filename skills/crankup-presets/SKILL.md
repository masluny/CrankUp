---
name: crankup-presets
description: Design, write, check and level guitar presets for CrankUp, the guitar effects app (.crankup files). Use when asked to make, tune, fix or review a CrankUp preset, tone, rig or patch, including presets with scenes, or to recreate a described guitar sound in CrankUp. Covers the .crankup XML format, all 33 effects, signal-chain order, gain staging and measuring the result on CrankUp's own audio engine.
---

# CrankUp presets

A CrankUp preset is a chain of up to 24 effects with a master level, a tempo and up to four
scenes (A–D), saved as a `.crankup` XML file. A good preset is in tune with what the player
asked for, plays well (the right amount of gain, touch and tail for the part), sits at the
same loudness as every other preset, and never clips. You cannot listen, so you design from
what each effect does and then **measure** the result on the real engine: that is what the
tool in `scripts/` is for. Never hand over a preset you have not checked with it.

## The tool

`scripts/crankup_preset.py` (Python 3, standard library only) works inside a clone of
https://github.com/masluny/CrankUp, which holds the effect catalogue and the engine. It finds
the clone it sits in, or takes `--repo PATH` / `CRANKUP_REPO`. Measuring compiles
`engine/tests/preset_probe.cpp` with clang++ or g++ once.

```bash
python3 scripts/crankup_preset.py effects                 # every effect, control, range and sweet spot
python3 scripts/crankup_preset.py effects "tube amp"      # one effect
python3 scripts/crankup_preset.py refs --bank metal --full # factory tones: chains, values, measurements
python3 scripts/crankup_preset.py build my.json -o "My Preset.crankup"
python3 scripts/crankup_preset.py check "My Preset.crankup" --role A:rhythm --role B:lead --ref "Modern Chug"
```

`check` reads the file exactly as CrankUp does and reports what CrankUp would silently change
(out-of-range values are clamped, extra values dropped), prints every scene's chain in words,
flags sound-design mistakes, renders each scene through the engine with a modelled guitar DI
at soft, normal and hard picking, and compares the numbers with factory tones.

## Workflow

1. **Pin down the brief.** Style and era, the part (rhythm, lead, clean, quiet intro, pad),
   how it is played (palm mutes, chords, single notes, arpeggios), pickups if known, the
   song's tempo and key when delays, tremolo or the harmonizer must follow them, and whether
   it needs scenes (verse / chorus / solo). If the request names a song or artist, take the
   sound it describes (gain, era, effects), not the name (see Rules).
2. **Find references.** `refs --full` lists the 64 factory sounds by bank with their chains,
   values and measurements. Pick one or two closest in style. Trust their tone and touch;
   for loudness, trust only those near -27.5 dBFS RMS (the Studio & Stage bank was levelled
   with this tool): the oldest tones (Classic Tones, the first Vocal Melodies and Space &
   Ambient) keep their original, uneven levels.
3. **Design the chain** in signal order (see `reference/sound-design.md`): dynamics and
   filters, drives, amp, cabinet, EQ, modulation, delay, reverb. Choose every value on
   purpose from `effects` and the notes in `reference/effects.md`, not by leaving defaults.
4. **Write the file.** Either write a JSON spec and run `build` (effects and controls by name,
   choices by label, ranges checked) or write the XML directly (`reference/format.md`).
5. **Check and measure:** `check FILE --role … --ref …`. Fix every ERROR. Then iterate:
   - Loudness: move the preset `master` (or the Tube Amp Master, or a scene's boost) by the
     dB the tool reports until each scene is within ±1 dB of its role target
     (rhythm/clean -27.5, lead -26, quiet -28.5 dBFS RMS).
   - Headroom: hot peak at -5 dBFS or lower; never above -3.
   - Tone: compare the band columns with your references. Several dB more in 3.5k/7k than a
     reference of the same style means fizz or harshness (lower Treble/Presence or the
     cabinet's High Cut, try the Ribbon mic); more in 40/100 means boom (raise the cabinet's
     Low Cut, lower Bass); more in 250 means mud.
   - Touch, tail, width and noise against the style: see the legend `check` prints.
6. **Describe it.** Set `description` (at most 400 characters): how to play it (pickup,
   picking, which scene is for what, any key or tempo it expects, what to map to an
   expression pedal). Factory tones in the catalogue carry this as `<hint>`.
7. **Deliver** the `.crankup` file with a short summary: the chain, what each scene does, the
   measured levels, and how to load it (below).

## Rules

- Valid values only. Every control has a range and step (`effects`); choices (amp model,
  speaker, mic, delay mode, sync, key, scale, voice) are whole numbers indexing their labels.
  Give every control of an effect a value, in catalogue order.
- Level-match: every scene within ±1 dB of its role target, scenes of one preset within 3 dB
  of each other unless a jump is the point, hot peak ≤ -5 dBFS. Make up level after an amp
  with the Tube Amp's Master (it is loudness-matched across Gain, so Gain never sets volume),
  then trim with the preset master, keeping master at 0 dB or below.
- An amp is always followed by a Cabinet. Gate first, wah/octaver/compressor before the drive,
  delays and reverbs at the end.
- High gain gets a Noise Gate; the measured idle noise should read gated (—) or below -55 dBFS.
- Set `tempo` to the song's BPM when anything follows it (Digital Delay Sync), and compute
  Tape Echo and Tremolo times from it.
- Names: short and descriptive of the sound ("Glass Funk", "Modern Chug"). **Factory presets
  (the catalogue in `shared/catalog.xml`) never contain song titles or artist names.** A
  player's own preset may be named after their song if they ask for that.
- Never write a preset into the player's My Presets folder or overwrite one of theirs unless
  they ask; deliver the file.

## Loading a preset

- Open it in CrankUp with ⌘O (Ctrl+O on Windows) or drag it onto the window. On Windows a
  double-click also opens it.
- To keep it in My Presets, save it from the app, or copy it to
  `~/Library/Application Support/CrankUp/Presets/` (macOS) or
  `%LOCALAPPDATA%\CrankUp\Presets\` (Windows).

## Files

- `reference/format.md`: the `.crankup` format (one chain with scene values, or a separate
  preset per scene) and the JSON spec `build` reads.
- `reference/effects.md`: all 33 effects, their controls, ranges, defaults, the values factory
  tones use, and how each behaves in this engine. Generated: `effects --markdown`.
- `reference/sound-design.md`: chain order, gain staging, the measurements, recipes per
  style, scenes, and the mistakes to avoid.
- `examples/`: finished presets with their specs, checked and levelled with the tool.
