# The .crankup format

A UTF-8 XML file with the extension `.crankup`. CrankUp 3 reads and writes it on macOS and
Windows (`desktop/src/model.rs`: `Rig::to_xml` and `Rig::parse`). Files from CrankUp 2 and
Copperline (`<copperline>` root, `.copper`) open too.

## Root

```xml
<?xml version="1.0" encoding="utf-8"?>
<crankup version="1" name="Glass Funk" master="-1" tempo="104" description="…">
    <pedal …/> …
</crankup>
```

| Attribute | Required | Meaning |
|---|---|---|
| `version` | yes | always `1` |
| `name` | yes | the preset's name, at most 100 characters |
| `master` | yes | output level after the chain, dB, -60 … 6 (missing: -6). Keep it ≤ 0 |
| `tempo` | no | BPM, 20 … 320 (default 120). Synced delays and the metronome follow it |
| `description` | no | the player's notes, at most 400 characters; a line break is `&#10;` |
| `scene` | no | the scene the preset opens in, 0 … 3 (A … D), default 0 |
| `separate` | no | `true`: every scene is a preset of its own (see below) |
| `sceneName` | with `separate` | the name of the sound in the opening scene |

Escape `& < > " '` in attributes as `&amp; &lt; &gt; &quot; &apos;`.

## Pedals

Each effect is a `<pedal>` in chain order, signal flowing from the first to the last, with one
`<value>` per control **in catalogue order** (see `effects.md`):

```xml
<pedal kind="18" on="true">      <!-- Tube Amp -->
    <value>2</value>             <!-- Model: 2 = Crunch -->
    <value>4</value>             <!-- Gain -->
    <value>4.5</value>           <!-- Bass -->
    <value>6</value>             <!-- Middle -->
    <value>4.5</value>           <!-- Treble -->
    <value>4</value>             <!-- Presence -->
    <value>2</value>             <!-- Master, dB -->
</pedal>
```

- `kind`: the effect, 0 … 32.
- `on`: `true` or `false` (bypassed; delays and reverbs let their tails ring out).
- Values are plain numbers (`-54`, `0.8`). A choice is the index of its label
  (Speaker `1` = 4×12 Modern).
- What CrankUp does with mistakes, silently: a value outside its range is clamped, a missing
  value becomes the default, extra values are dropped. `check` reports all three as errors or
  warnings, because the result is not what was written.
- XML comments are allowed and ignored (CrankUp drops them when it saves).
- `<impulse name="…" rate="48000">base64 of little-endian float32 samples</impulse>` inside a
  Cabinet holds a custom impulse response (at most 65536 samples). Presets made without the
  player's own IR file should use the built-in speakers instead.

## Scenes, mode 1: one chain, four settings (the default)

The scenes are four settings of the same chain, for a verse, chorus and solo of one sound.
The `<value>`s are the opening scene. A pedal that differs in another scene holds a
`<scene>` with that scene's on/off and **all** its values:

```xml
<pedal kind="29" on="false">     <!-- Clean Boost, off in scene A -->
    <value>2.5</value><value>0</value><value>0</value>
    <scene index="1" on="true" values="2.5 0 0"/>   <!-- on in scene B -->
</pedal>
```

- `index` is 0 … 3 and never the opening scene.
- A scene counts as used when any pedal has an entry for it. CrankUp's own Copy Scene writes
  an entry into every pedal; do the same, so the scene is complete and obvious.
- A scene with no entries plays the opening scene's settings.
- The master is shared by all scenes: make a louder lead scene with a Clean Boost after the
  cabinet that is on only there, or a higher Tube Amp Master in that scene.

## Scenes, mode 2: a separate preset per scene

With `separate="true"` each scene holds a chain and master of its own, for a song whose parts
need different rigs. The root's pedals and `master` are the opening scene's sound, named by
`sceneName`; every other scene is a `<scene>` at the root:

```xml
<crankup version="1" name="Song Parts" master="-1" tempo="96" separate="true" sceneName="Clean Verse">
    <pedal kind="21" on="true">…</pedal>
    …
    <scene index="1" name="Heavy Chorus" master="-1.5">
        <pedal kind="0" on="true">…</pedal>
        …
    </scene>
</crankup>
```

Pedals inside these scenes carry no `<scene>` entries of their own.

## The JSON spec for `build`

`crankup_preset.py build spec.json -o "Name.crankup"` writes the XML above from a spec that
names effects and controls, so values cannot land in the wrong slot. Names are matched without
case or spaces; choices take their label (`"4x12 Modern"`, `"1/8."`, `"Eb"`, `"+3rd"`) or index.
A missing control gets its default and a note; out-of-range values stop the build.

One chain with scene settings:

```json
{
  "name": "Brit Rock Rhythm and Lead",
  "description": "Rhythm in A; B adds gain, a boost and a dotted-eighth echo for the solo.",
  "master": -1,
  "tempo": 120,
  "chain": [
    {"effect": "Noise Gate", "Threshold": -54, "Release": 100, "Range": -60},
    {"effect": "Tube Amp", "Model": "Crunch", "Gain": 4, "Bass": 4.5, "Middle": 6, "Treble": 4.5, "Presence": 4, "Master": 2},
    {"effect": "Cabinet", "Low Cut": 75, "High Cut": 7500, "Level": 0, "Speaker": "4x12 Classic", "Mic": "Dynamic"},
    {"effect": "Clean Boost", "on": false, "Boost": 2.5, "Bass": 0, "Treble": 0},
    {"effect": "Digital Delay", "on": false, "Time": 375, "Sync": "1/8.", "Feedback": 25, "Mix": 18,
     "Mode": "Analog", "Tone": 4200, "Mod": 15, "Spread": 30},
    {"effect": "Room Reverb", "Decay": 1.2, "Damping": 55, "Mix": 10}
  ],
  "scenes": {
    "B": {"Tube Amp": {"Gain": 5.5}, "Clean Boost": {"on": true}, "Digital Delay": {"on": true}}
  }
}
```

- `scenes` maps B, C or D to changes from the chain: `{"<effect>": {"on": …, "<control>": …}}`.
  When an effect appears twice, name it by position: `"#4"`.
- `start` picks the opening scene (default `"A"`).
- `comment` (anywhere at the top or in a chain entry, also `why`) is ignored: use it to note
  the reasoning.

A separate preset per scene:

```json
{
  "name": "Song Parts",
  "tempo": 96,
  "separate": true,
  "sounds": {
    "A": {"name": "Clean Verse", "master": -1, "chain": [ … ]},
    "B": {"name": "Heavy Chorus", "master": -1.5, "chain": [ … ]}
  }
}
```
