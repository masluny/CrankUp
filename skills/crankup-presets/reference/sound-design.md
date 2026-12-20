# Designing a CrankUp preset

## 1. Start from the part, not the effects

Decide three things before choosing any effect:

- **The part:** rhythm, lead, clean, quiet (intro, verse, pad under a band). It sets the
  loudness target and how much gain, compression and echo the sound can carry.
- **The gain:** clean, edge of breakup, crunch, high gain, fuzz. It picks the amp model and
  whether a gate, a boost or a tight low end is needed.
- **The space:** dry, a little room, a rhythmic echo, a big wash. It picks the time effects
  and how wet they are. Most parts need less than you think: factory rooms sit at 10–14 % mix.

## 2. Chain order

Signal flows from the first pedal to the last. The default order:

1. Noise Gate (hears the guitar before any gain)
2. Octaver, Auto Swell, Volume Pedal for swells (track or shape the clean signal)
3. Compressor or Studio Compressor (sustain into the amp)
4. Wah Pedal, Auto-Wah (filters before the drive)
5. Pitch Shifter for twelve-string or doubling (before the amp, on a clean signal)
6. Drives: Clean Boost, Overdrive, Distortion, Fuzz
7. Phaser, Lamp Vibe, Tremolo in front of the amp for vintage sounds
8. Amp: Tube Amp (or the older Amp Head)
9. Cabinet, always straight after the amp
10. EQ: Parametric, Graphic, Three Band
11. Harmonizer (a second guitarist after the amp)
12. Modulation: Stereo Chorus, Flanger, Rotary Speaker, Phaser, Tremolo
13. Clean Boost as a solo boost, Volume Pedal (after the drive, before the tails)
14. Delays: Digital Delay, Tape Echo
15. Reverbs: Room, Plate, Hall (and Spring when it is not in front of the amp)

Deliberate exceptions found in the factory tones: Spring Reverb in front of a clean amp for
surf; Tremolo in front of the amp for a vintage combo; Fuzz into a Cabinet with no amp at all;
a Compressor after the cabinet only to level. `check` warns about the order mistakes that
nearly always sound wrong (an amp with no cabinet, echoes in front of the amp, an octaver
after a drive).

## 3. Gain staging and loudness

- The **Tube Amp is loudness-matched**: turning Gain up changes the character, not the volume.
  Its **Master** (dB) is the make-up after the amp; factory tones use +0.5 to +5.5 dB.
- The **Amp Head is not**: more Gain is louder, balance it with its Master.
- Drives have a **Level**: about -4 to -7 dB is unity for the Overdrive as a main drive, -1 to
  +1 dB when it boosts an amp; Fuzz about -3 dB, Distortion -6 dB.
- The **preset master** trims the whole preset; keep it between about -6 and 0 dB.
- The Cabinet's Level stays at 0; its speakers and mics are level-matched to each other.

Loudness targets, measured by `check` on the modelled DI at normal picking (RMS of the played
part): **rhythm and clean -27.5 dBFS, lead -26 (1.5 dB above), quiet -28.5 (1 dB below)**.
The dry DI itself is -27.8, so a rhythm preset is as loud as the guitar plugged straight in,
and every preset sits at the same level as the factory tones made after 2.8. Allowed: ±1 dB
of the target; CI refuses factory tones outside -32 … -22. Hot peak (hard picking) at -5 dBFS
or below; above -3 the output stage starts to clip. Clean, dynamic sounds peak highest.

## 4. Reading the measurements

`check` prints one row per scene, then your `--ref` tones and the closest factory sounds.
Typical values by style, from the factory tones:

| Figure | Clean | Crunch / blues | High gain | Fuzz | Ambient |
|---|---|---|---|---|---|
| touch (dB) | 9–11 | 4–8 | 1–3 | 1–3 | 6–10 |
| tail (dB) | room: -32 … -48 | -35 … -40 | — (gated) | -17 … -35 | -1 … -10 |
| width (dB) | — … -25, chorus -10 … -15 | -25 … -30 | — | -15 … -22 | -3 … -6 |
| noise (dBFS) | -70 … -80 | -60 … -65 | — (gated) | -52 … -62 | -70 … -80 |
| 1.5k band | -16 … -21 | -12 … -19 | -9 … -12 | -13 … -17 | -19 … -22 |
| 3.5k band | -32 … -42 | -31 … -37 | -25 … -29 | -28 … -31 | -28 … -40 |

- **touch** is how much quieter soft picking is. A clean sound that measures 3 is
  over-compressed; a metal rhythm that measures 8 will feel weak and uneven.
- **tail**: — means the sound stops dead when the strings are muted (right for tight
  rhythm). Around -35 is a short room, -15 to -20 a lead echo, above -10 a wash.
- **width**: — is mono. Chorus, ping-pong and big reverbs widen it.
- **noise**: what the chain does to pickup hiss with nothing played. Above -55 dBFS the
  preset hisses audibly in stops: add a gate or raise its threshold.
- **bands**: the share of the spectrum in seven bands. Compare with references of the same
  style: 3 dB or more above them in 3.5k and 7k is fizz; in 40 and 100, boom; in 250, mud;
  well below in 600 and 1.5k, a sound that disappears in a band mix.

## 5. Recipes

Starting points, each measured with the preset master at -1 dB: they land within about 1 dB
of their target, but every new preset still needs `check` and a level trim.

**Sparkling clean / funk.** Compressor (Threshold -26, Ratio 4, Makeup 3) › Tube Amp Clean
(Gain 3, Bass 4.5, Middle 5, Treble 5.5, Presence 4.5, Master ≈ +2) › Cabinet 2×12 Open,
Condenser, Low Cut 90, High Cut 10000 › Stereo Chorus (0.5 Hz, 2.5 ms, 20 %) or Room (1.2 s,
10 %). For funk add an Auto-Wah after the compressor (Sensitivity 22, Frequency 300,
Resonance 62, Voice 20). Touch 8–10.

**Jangle / indie.** Studio Compressor (-28, 4:1, 12 ms, 180 ms, Makeup 6) › Pitch Shifter +12,
Detune 8, Mix 30 for twelve-string › Tube Amp Chime (Gain 3, Treble 5, Presence 4.5, Master ≈ +1) ›
Cabinet 2×12 Open › Room 1.2 s, 12 % or a Tape Echo slapback 110 ms, 0 %, 18 %.

**Blues, edge of breakup.** Overdrive as a push (Drive 4, Tone 3600, Level -2) › Tube Amp
Crunch (Gain 2, Bass 4.5, Middle 6, Treble 4.5, Presence 4, Master ≈ 0) › Cabinet 1×12 Combo
or 4×10 Vintage, Low Cut 80, High Cut 7000 › Spring (Dwell 50, 1.8 s, Tone 50, Mix 12) or
Room 10 %. Touch about 6: rolling back the guitar's volume cleans it up. Gain 3.5 and a
Level 0 push measure touch 3.5 and 3 dB louder: already a crunch, no longer breakup.

**Classic rock.** Clean Boost (3 dB, Bass -3) › Tube Amp Crunch or Drive (Gain 2–4, Middle 6,
Treble 4.5, Presence 4, Master ≈ +2) › Cabinet 4×12 Classic, Dynamic, Low Cut 75, High Cut 7000 › Parametric EQ (Low Cut 80,
350 Hz -2, 1800 Hz +1.5, High -3, High Cut 7500) › Room 1 s, 10 %.

**Hard rock / singing lead (role lead).** Noise Gate (-54, 120 ms, Range -55) › Overdrive push
(Drive 6, Level 0) › Tube Amp Lead (Gain 5, Middle 6, Treble 4.5, Presence 4, Master ≈ +3) ›
Cabinet 4×12 Classic, High Cut 7000 › Digital Delay Sync 1/8., Feedback 25, Mix 18, Analog, Tone 4200 › Hall (2.4 s,
Size 60, Low Cut 200, Mix 14).

**Modern metal rhythm.** Noise Gate (-50, 60 ms, -70) › Clean Boost (5 dB, Bass -8) › Tube Amp
Modern or Metal (Gain 2.5–4, Bass 5.5, Middle 5.5, Treble 4.5–5, Presence 4, Master ≈ +3) ›
Cabinet 4×12 Modern or Classic, Low Cut 85–100, High Cut 7000, **Ribbon** mic › Graphic EQ
(100 +1.5, 400 -1.5, 3.2k -2.5, 6.4k -2). No reverb on the rhythm. Touch about 1, tail —,
noise —. The same chain with a Dynamic mic, Gain 4 and High Cut 7200 measured 4 dB more at
3.5 kHz and 15 dB more at 7 kHz than the factory Modern Chug: fizz.

**Thrash.** Noise Gate (-48, 40 ms, -75) › Distortion (Drive 68, Tight 150, Tone 4600,
Level -6) › Tube Amp Drive (Gain 3, Treble 4.5, Presence 4, Master ≈ +2) › Cabinet 4×12
Classic, Low Cut 85, High Cut 7000 › Three Band EQ (Bass 1, Middle -1, Treble 1).

**Fuzz.** (Octaver or Lamp Vibe first) › Fuzz (70, Tone 40, Mid +2, Level -4.5) › Cabinet
4×12 Classic, Ribbon, Low Cut 70, High Cut 6500 › Plate (2.5 s, Pre-delay 30, 20 %). No amp
needed. It hisses near -58 dBFS: gate it (-56, 150 ms, -50) if stops must be silent.

**Surf.** Spring Reverb (Dwell 65, 2.8 s, Tone 55, Mix 35) › Tube Amp Clean (Gain 4.5, Treble
5.5, Master ≈ +0.5) › Cabinet 4×10 Vintage or 2×12 Open, Low Cut 70, High Cut 7500.

**Country / chicken picking.** Studio Compressor (-28, 4:1, Attack 3, Release 250, Makeup 6)
› Tube Amp Clean (Gain 4, Bass 4, Middle 4, Treble 5, Presence 4, Master ≈ +3) › Cabinet 2×12 Open › Digital Delay
120 ms, Feedback 10, Mix 20, Tape › Hall 2.6 s, 14 %.

**Ambient pad (role quiet or clean).** Studio Compressor › Auto Swell (Attack 700, -45) ›
Digital Delay Ping-Pong Sync 1/4. or 1/2, Feedback 40, Mix 30, Tone 4500 › Hall (7 s, Size
90, Pre-delay 40, Low Cut 180, Mod 45, Shimmer 30, Mix 38). Width -3 to -6, tail near 0.

## 6. Scenes

- **One chain with four settings** (the default) when the parts share a rig: A rhythm, B lead
  (more gain, a Clean Boost after the cabinet, the delay on), C clean (amp Gain down, Chorus
  on), D an ambient or quiet variant. Level each scene for its role.
- **A separate preset per scene** when the parts need different chains (a clean verse with
  a compressor and chorus, a high-gain chorus with a gate). Set `separate` and give each
  scene a name, chain and master.
- Keep the jump between scenes musical: within 3 dB unless the change is the point.
- Mention in the description what each scene is for.

## 7. Mistakes the tool will not always catch

- Defaults left everywhere: the result is generic. Choose the values.
- Too much gain for the part: chords turn to mush. Crunch for chords, more only for single
  notes and palm mutes.
- Too much of everything wet: the guitar loses its attack and sits behind the band.
- Bright: the Tube Amp at noon plus a condenser mic plus a High Cut of 12000 Hz is harsh.
- A harmonizer, octaver or tremolo set for one key or tempo without saying so.
- Song or artist names in factory presets.
