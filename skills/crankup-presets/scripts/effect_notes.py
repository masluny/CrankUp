"""How each effect behaves in CrankUp's engine and where its sweet spots are, by kind.
Read by `crankup_preset.py effects`; the ranges and factory values come from the catalogue."""

NOTES = {
    0: """**Noise Gate.** Opens when the input's peak passes Threshold; closed, it lowers the signal by Range.
Put it first, where it hears the guitar before any gain. High gain needs it: -50 to -45 dB with
Release 40–80 ms keeps palm-muted riffs tight; leads want -56 to -52 dB, Release 100–150 ms and a
softer Range (-60 to -40 dB) so sustained notes are not cut off. Clean sounds rarely need one.""",
    1: """**Compressor** (simple, fast). Threshold -28 to -20 dB, Ratio 2.5–4, Makeup sets the level after it
(1–5 dB). In front of the amp it adds sustain and evens picking (funk, country, clean arpeggios); after
the cabinet it only levels. For control over attack, use the Studio Compressor.""",
    2: """**Overdrive.** Two jobs. As a boost in front of a driven amp: Drive 3–9 dB, Level -1 to +1 dB, Tone
3600–6000 Hz; its bass cut before the clipping tightens the amp, the classic metal and blues-rock push.
As the main drive into a clean amp: Drive 14–30 dB, Level -7 to -4 dB. Tone below 3000 Hz is dark and
woolly, above 6000 Hz fizzy.""",
    3: """**Amp Head** (the 2.x amp, kept for old presets). Gain 1–33 dB, Tone is a treble roll-off
(lower is darker), Master is its output level and is NOT level-matched: more Gain is louder, so balance
it with Master. Prefer the Tube Amp for new presets.""",
    4: """**Cabinet.** Always right after the amp (or after a fuzz or drive used without an amp). Low Cut 65–90 Hz
for most sounds, 100–160 Hz to thin a rhythm part or tighten metal; High Cut 7000–9000 Hz, 4000–6000 Hz
for dark or lo-fi, 10000–13500 Hz for bright cleans. Leave Level at 0.
Speakers (level-matched, so switching changes colour only): 4×12 Classic balanced, the default;
4×12 Modern tight lows, scooped low mids, more bite (metal); 2×12 Open light lows, chiming upper mids
and air (cleans, jangle, country); 1×12 Combo boxy mids, soft top (blues, jazz, lo-fi); 4×10 Vintage
warm hump near 1 kHz, early roll-off (vintage blues, surf).
Mics: Dynamic neutral and mid-forward; Condenser about +3.5 dB of air above 6.5 kHz (cleans);
Ribbon darker (-5 dB near 4.2 kHz) with a rounder low end (tames fizz on high gain and fuzz).""",
    5: """**Three Band EQ.** Broad bands split at 220 Hz and 2.2 kHz. Small moves (±1–4 dB) are plenty; ±18 is
extreme. After the cabinet it shapes the sound; in front of a high-gain amp, Bass -3 to -8 tightens it.""",
    6: """**Stereo Chorus.** Rate 0.3–0.8 Hz lush and slow, 1–1.5 Hz warble; Depth 2–4 ms; Mix 20–35 %. Above
50 % it turns seasick. After the cabinet so it widens the finished sound.""",
    7: """**Tremolo.** To lock it to a song: Hz = BPM / 60 × pulses per beat (eighths × 2, triplets × 3,
sixteenths × 4); 100 BPM in eighths is 3.3 Hz. Depth 40–70 % classic, 90–100 % choppy. Before the amp
is the vintage-combo sound, after the cabinet the modern one. It lowers the average level about 1–2 dB:
check it with --role quiet or raise the master.""",
    8: """**Tape Echo.** Time in ms only (no tempo sync): a quarter note is 60000 / BPM ms, a dotted eighth
0.75 of that, an eighth half. Slapback 80–140 ms with Feedback 0–10 % and Mix 15–25 %; lead echo
300–450 ms, Feedback 25–35 %, Mix 18–25 %. Repeats darken as they circulate. Use the Digital Delay when the
time should follow the tempo.""",
    9: """**Room Reverb.** Decay 0.6–2.5 s, Damping 45–65 %, Mix 8–15 % adds life without washing out; most
factory tones sit at Mix 10–14 %. For long, lush tails use the Plate or the Hall.""",
    10: """**Fuzz.** Fuzz 50–80 % (35 % is a gritty edge, 100 % a wall), Tone 30–50 % (higher is brighter and
harsher), Mid +2 to +5 dB to cut through a band, -6 dB for a scooped wall; Level -4 to -2 dB is about
unity. Factory fuzz tones go straight into a Cabinet with no amp. Put the Octaver, Lamp Vibe or a wah in
front. It hisses: idle noise of -55 to -60 dBFS is normal, add a gate for stops.""",
    11: """**Auto-Wah** (envelope filter). Sensitivity 16–24 dB, Frequency 160–420 Hz (where it rests when you
play softly), Resonance 50–80 %, Voice 10–30 % thick low-pass funk, 60–85 % nasal wah. In front of the amp,
after a compressor so every note opens it the same amount. Clean or lightly driven.""",
    12: """**Phaser.** Rate 0.4–0.6 Hz slow swirl, 2–4 Hz fast; Depth 75–85 %; Resonance 18–35 % (higher is
sharper and more vocal); Mix 50 % gives the deepest notches. In front of the amp in both factory tones.""",
    13: """**Flanger.** Rate 0.08–0.15 Hz for a slow jet; Depth 60–80 %; Feedback +40 to +65 % ringing jet,
negative values hollow and metallic; Mix 35–50 %. After the cabinet over high gain, in front of the amp
for a vintage sweep.""",
    14: """**Lamp Vibe.** Rate 2.5–4.5 Hz, Intensity 60–80 %, Mix 50 % for the chorus voicing (100 % is pure
vibrato). In front of a fuzz or amp, as in the classic psychedelic chain.""",
    15: """**Plate Reverb.** Dense and smooth. Decay 1.6–3 s for a part, 5–7.5 s for ambient leads; Damping
30–45 %; Pre-delay 20–40 ms keeps the attack clear of the tail; Mix 14–25 % (up to 40 % for pads).""",
    16: """**Distortion.** Drive 60–76 %, Tight 110–190 Hz (higher keeps palm mutes articulate), Tone
4300–5200 Hz, Level -6 dB. Factory thrash tones run it into an amp as the main gain. Straight into a
cabinet it is harsh: lower the cabinet's High Cut and try the Ribbon mic.""",
    17: """**Harmonizer.** Set Key and Scale to the song; Voice picks the interval (+3rd major or minor as the
scale requires); Mix 40–75 %. After the amp and cabinet it sounds like a second guitarist. Single notes
only, chords confuse it. Always tell the player which key the preset expects.""",
    18: """**Tube Amp.** The main amp. Gain sweeps a model's own range: Clean 0–22 dB, Chime 6–32, Crunch 10–38,
Drive 14–46, Lead 18–50, Modern 20–54, Metal 22–58, so Gain 5 on Metal is far heavier than on Crunch.
Loudness is matched across Gain: Gain shapes the character, Master (dB) sets the level. Factory tones
use Gain 2.5–4.5 and Master +0.5 to +5.5 dB to make up for the cabinet.
Tone stack, from 5 (flat): Bass shelf at 120 Hz and Middle at 650 Hz move 2.4 dB per step, Treble
shelf at 2.8 kHz 2.4 dB per step, Presence at 3.6 kHz 1.6 dB per step. At 5/5 it is bright: Treble
4–5, Presence 4–4.5 with the cabinet's High Cut at 7000–8000 Hz is a safe start.
Models: Clean (scooped, big headroom; Gain 0–4.5 stays clean), Chime (jangle, indie, class-A sparkle),
Crunch (classic rock), Drive (hard rock), Lead (smooth singing solos), Modern (tight, scooped high
gain), Metal (tightest lows, forward mids). Lead, Modern and Metal barely react to picking strength and
need a gate; a Clean Boost with Bass -6 to -8 in front tightens them further.""",
    19: """**Parametric EQ.** The studio fix after the cabinet: Low Cut 70–100 Hz, Lo-Mid at 300–450 Hz -2 to
-4 dB to clear mud, Hi-Mid at 1.5–2.5 kHz +1.5 to +3 dB for bite, High -2 to -4 dB and High Cut
6000–8000 Hz to take the fizz off high gain.""",
    20: """**Graphic EQ.** Seven octave bands plus Level (make-up). Rhythm: cut 400 Hz; solo: lift 800 Hz and
1.6 kHz 2–4 dB; fizz: cut 3.2k and 6.4k 2–3 dB. Moves of 1–4 dB; use Level to keep the loudness.""",
    21: """**Studio Compressor.** Threshold -30 to -26 dB, Ratio 3–6, Attack 3–12 ms (10–30 ms lets the pick
through), Release 150–250 ms, Knee 6 dB, Makeup 4–10 dB, Mix 100 % (50–70 % for parallel compression
that keeps the attack). In front of the amp for clean, country and jangle sustain.""",
    22: """**Digital Delay.** Sync > Off locks Time to the preset's tempo attribute (set "tempo" to the song's
BPM): 1/8. is the dotted-eighth rhythm echo, 1/4 a plain quarter. Modes: Digital clean, Analog dark and
gritty, Tape with wow, Ping-Pong across the sides, Reverse. Feedback 10–40 %, Mix 15–30 %, Tone
3800–5000 Hz so the repeats sit behind the guitar, Mod 10–30 %, Spread 20–80 %. After the cabinet, before
the reverb.""",
    23: """**Hall Reverb.** Decay 2.2–4 s for a part, 6–20 s for drones and pads; Size 60–90 %; Pre-delay
20–40 ms; Damping 40–55 %; Low Cut 150–200 Hz keeps chords clear; Mod 25–45 %; Shimmer 0 % for most parts,
20–40 % for rising pads; Mix 14–25 % (30–40 % for ambient). Last in the chain.""",
    24: """**Spring Reverb.** Dwell 45–65 % (more splash when you dig in), Decay 2–3 s, Tone 50–60 %, Mix 25–35 %.
In front of a clean amp for surf (the tank drives the amp), or after the cabinet for a combo's spring.""",
    25: """**Rotary Speaker.** Speed Slow or Fast: give scene A Slow and scene B Fast and the horn and drum
spin up and down at their own pace when the player switches. Drive 20–30 %, Balance 55 %, Mix 100 %.
After the cabinet.""",
    26: """**Pitch Shifter.** Works on chords. Twelve-string: Shift +12, Detune 8 ct, Mix 30 % in front of a
clean amp. Doubler: Shift 0, Detune 6–10 ct, Mix 50 %. Octave down for riffs: Shift -12, Mix 40–60 %.""",
    27: """**Octaver.** First in the chain, on a clean signal, single notes on the neck pickup. Sub 40–70 %, Sub 2
for a synth-bass bottom, Up 60–80 % in front of a fuzz for a ringing upper octave, Dry 40–80 %, Tone
400–600 Hz.""",
    28: """**Bit Crusher.** Bits 8–12, Rate 8000–16000 Hz, Tone 3500–9000 Hz. Mixed under the guitar (Mix
30–50 %) the attack stays clear and the grit sits behind it. After the cabinet.""",
    29: """**Clean Boost.** In front of the amp: Boost 3–7 dB with Bass -3 to -8 dB pushes and tightens it. At the
end of the chain (before delays and reverbs): Boost 2–3 dB turned on only in a lead scene is how a
one-chain preset gets a louder solo.""",
    30: """**Wah Pedal.** Position 0–100 % sweeps 350 Hz–2.2 kHz; parked at 35–45 % it is the cocked-wah honk.
Resonance 55–70 %. In front of the amp. Tell the player to map Position to an expression pedal
(right-click, MIDI Learn) if they want to rock it.""",
    31: """**Volume Pedal.** After the drive (so the gain stays the same when it moves) and before delays and
reverbs (so the tails ring out). Leave it at 100 % unless the preset is for swells; MIDI Learn maps it to
an expression pedal.""",
    32: """**Auto Swell.** Attack 400–1000 ms, Threshold about -45 dB (under the picked level). Before delays and
reverbs, which turn the swells into pads; a compressor in front makes every note trigger the same.""",
}
