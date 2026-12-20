#!/usr/bin/env python3
"""Build, check and measure CrankUp presets (.crankup files).

  effects [NAME|KIND] [--markdown]   every effect, its controls and the values factory tones use
  refs [--bank B] [--name N] [--full]  factory tones with their chains and measurements
  build SPEC.json -o OUT.crankup     writes a preset from a readable spec (effects and controls by name)
  check FILE.crankup [--role ...] [--ref NAME ...]
                                     validates the file as CrankUp reads it, decodes it, flags
                                     sound-design mistakes and measures every scene on the real engine

Standard library only. Needs a CrankUp checkout (shared/catalog.xml and engine/): the one this
script sits in, --repo, or CRANKUP_REPO. Measuring compiles engine/tests/preset_probe.cpp with
clang++ or g++ (or $CXX) once into a cache folder.
"""
import argparse
import csv
import hashlib
import json
import math
import os
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ beside the skill

SCENES = "ABCD"
LIMIT = 24
NAME_LIMIT = 100
DESCRIPTION_LIMIT = 400
# Digital Delay Sync: beats per note value (Off, 1/2, 1/4., 1/4, 1/4T, 1/8., 1/8, 1/8T, 1/16).
SYNC_BEATS = [0.0, 2.0, 1.5, 1.0, 2.0 / 3.0, 0.75, 0.5, 1.0 / 3.0, 0.25]

# Effect kinds, by catalogue order.
GATE, COMP, OVERDRIVE, AMP_HEAD, CAB, EQ3, CHORUS, TREMOLO, TAPE, ROOM = range(10)
FUZZ, AUTOWAH, PHASER, FLANGER, VIBE, PLATE, DIST, HARMONIZER, TUBE_AMP, PARAM_EQ = range(10, 20)
GRAPHIC_EQ, STUDIO_COMP, DELAY, HALL, SPRING, ROTARY, PITCH, OCTAVER, CRUSHER, BOOST = range(20, 30)
WAH, VOLUME, SWELL = range(30, 33)

AMPS = {AMP_HEAD, TUBE_AMP}
DRIVES = {OVERDRIVE, FUZZ, DIST}
TIME = {TAPE, ROOM, PLATE, DELAY, HALL}  # Spring is often in front of the amp, as in a surf rig.
REVERBS = {ROOM, PLATE, HALL, SPRING}
DELAYS = {TAPE, DELAY}

# Loudness targets on the probe's DI at normal picking (RMS of the played part, dBFS). The dry DI
# itself measures -27.8, so a rhythm preset at -27.5 is as loud as the guitar played straight in.
# A lead sits 1.5 dB above it, a quiet part (an intro, a tremolo verse, a pad under a band) 1 dB below.
ROLES = {"rhythm": -27.5, "clean": -27.5, "lead": -26.0, "quiet": -28.5}
BUDGET = (-32.0, -22.0)        # CI's limit for factory tones (normal RMS)
HOT_PEAK_FAIL, HOT_PEAK_AIM = -3.0, -5.0
BANDS = ["40", "100", "250", "600", "1.5k", "3.5k", "7k"]

# ---------------------------------------------------------------------------------------------
# Catalogue


class Dial:
    def __init__(self, e):
        self.name = e.get("name")
        self.unit = e.get("unit") or ""
        self.min = float(e.get("min"))
        self.max = float(e.get("max"))
        self.default = float(e.get("default"))
        self.step = float(e.get("step"))
        self.log = e.get("log") == "true"
        self.labels = e.get("labels").split("|") if e.get("labels") else None

    def show(self, v):
        if self.labels:
            i = int(round(v))
            return self.labels[i] if 0 <= i < len(self.labels) else f"?{num(v)}"
        unit = self.unit
        if unit in ("", ":1"):
            return f"{num(v)}{unit}"
        return f"{num(v)} {unit}" if unit not in ("%",) else f"{num(v)}%"


class Effect:
    def __init__(self, e):
        self.kind = int(e.get("kind"))
        self.name = e.get("name")
        self.group = e.get("group")
        self.about = (e.findtext("about") or "").strip()
        self.dials = [Dial(d) for d in e.findall("dial")]


class Tone:
    def __init__(self, e):
        self.bank = e.get("bank")
        self.name = e.get("name")
        self.master = float(e.get("master", "-6"))
        self.hint = (e.findtext("hint") or "").strip()
        self.pedals = [(int(p.get("kind")), [float(x) for x in p.get("values", "").split()]) for p in e.findall("pedal")]
        self.scene_name = e.get("sceneName")
        self.scenes = []
        for s in e.findall("scene"):
            pedals = [(int(p.get("kind")), [float(x) for x in p.get("values", "").split()]) for p in s.findall("pedal")]
            self.scenes.append((int(s.get("index")), s.get("name"), float(s.get("master", "-6")), pedals))


class Catalog:
    def __init__(self, path):
        root = ET.parse(path).getroot()
        self.effects = [Effect(e) for e in root.find("effects").findall("effect")]
        for i, e in enumerate(self.effects):
            assert e.kind == i, "catalogue effects must be in kind order"
        self.tones = [Tone(t) for t in root.find("tones").findall("tone")]
        self.banks = [b.get("name") for b in root.find("banks").findall("bank")]

    def effect_named(self, name):
        if isinstance(name, int) or (isinstance(name, str) and name.strip().isdigit()):
            k = int(name)
            return self.effects[k] if 0 <= k < len(self.effects) else None
        key = norm(name)
        for e in self.effects:
            if norm(e.name) == key:
                return e
        return None

    def tones_named(self, name):
        key = norm(name)
        exact = [t for t in self.tones if norm(t.name) == key]
        return exact or [t for t in self.tones if key in norm(t.name)]


def norm(s):
    s = unicodedata_fold(str(s))
    return re.sub(r"[\s_]+", "", s).lower()


ENHARMONIC = {"db": "c#", "d#": "eb", "gb": "f#", "g#": "ab", "a#": "bb"}


def unicodedata_fold(s):
    return (s.replace("×", "x").replace("♯", "#").replace("♭", "b").replace("−", "-").replace("–", "-")
            .replace("’", "'"))


def num(v):
    v = float(v)
    if v == 0:
        return "0"
    if v.is_integer():
        return str(int(v))
    return repr(round(v, 6))


def find_repo(arg):
    tries = []
    if arg:
        tries.append(Path(arg))
    if os.environ.get("CRANKUP_REPO"):
        tries.append(Path(os.environ["CRANKUP_REPO"]))
    here = Path(__file__).resolve()
    tries += list(here.parents)
    tries.append(Path.cwd())
    tries += list(Path.cwd().parents)
    for t in tries:
        if (t / "shared" / "catalog.xml").is_file() and (t / "engine" / "dsp.hpp").is_file():
            return t
    sys.exit("No CrankUp checkout found (shared/catalog.xml and engine/). Clone https://github.com/masluny/CrankUp "
             "and pass --repo PATH or set CRANKUP_REPO.")


# ---------------------------------------------------------------------------------------------
# The preset model, as CrankUp's desktop/src/model.rs keeps it


class Pedal:
    def __init__(self, kind, values, on=True):
        self.kind = kind
        self.values = list(values)
        self.on = on
        self.stash = {}        # scene index -> (on, values): this pedal in the other scenes
        self.impulse = None    # name of a custom impulse response (Cabinet only)


class Sound:
    def __init__(self, name, master, pedals):
        self.name, self.master, self.pedals = name, master, pedals


class Rig:
    def __init__(self, name, master):
        self.name = name
        self.description = ""
        self.master = master
        self.tempo = 120.0
        self.scene = 0
        self.separate = False
        self.scene_name = None
        self.pedals = []
        self.sounds = {}  # separate scenes: index -> Sound

    def used_scenes(self):
        if self.separate:
            used = set(self.sounds)
        else:
            used = {i for p in self.pedals for i in p.stash}
        used.add(self.scene)
        return sorted(used)

    def scene_sound(self, index):
        """The chain, master and name that play in a scene."""
        if self.separate:
            if index == self.scene:
                return Sound(self.scene_name or self.name, self.master, self.pedals)
            return self.sounds[index]
        chain = []
        for p in self.pedals:
            q = Pedal(p.kind, p.values, p.on)
            q.impulse = p.impulse
            if index != self.scene and index in p.stash:
                q.on, q.values = p.stash[index][0], list(p.stash[index][1])
            chain.append(q)
        return Sound(self.name, self.master, chain)


def esc(s):
    out = []
    for c in s:
        out.append({"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;", "\n": "&#10;"}.get(c, c))
    return "".join(out)


def to_xml(rig):
    out = ['<?xml version="1.0" encoding="utf-8"?>']
    head = f'<crankup version="1" name="{esc(rig.name)}" master="{num(rig.master)}" tempo="{num(rig.tempo)}"'
    if rig.description.strip():
        head += f' description="{esc(rig.description.strip())}"'
    if rig.scene:
        head += f' scene="{rig.scene}"'
    if rig.separate:
        head += ' separate="true"'
        if rig.scene_name:
            head += f' sceneName="{esc(rig.scene_name)}"'
    out.append(head + ">")

    def pedal(p, pad):
        out.append(f'{pad}<pedal kind="{p.kind}" on="{"true" if p.on else "false"}">')
        for v in p.values:
            out.append(f"{pad}    <value>{num(v)}</value>")
        for i in sorted(p.stash):
            on, values = p.stash[i]
            out.append(f'{pad}    <scene index="{i}" on="{"true" if on else "false"}" values="{" ".join(num(v) for v in values)}"/>')
        out.append(f"{pad}</pedal>")

    for p in rig.pedals:
        pedal(p, "    ")
    if rig.separate:
        for i in sorted(rig.sounds):
            s = rig.sounds[i]
            out.append(f'    <scene index="{i}" name="{esc(s.name)}" master="{num(s.master)}">')
            for p in s.pedals:
                pedal(p, "        ")
            out.append("    </scene>")
    out.append("</crankup>")
    return "\n".join(out) + "\n"


class Report:
    def __init__(self):
        self.errors, self.warnings, self.notes = [], [], []

    def error(self, m):
        self.errors.append(m)

    def warn(self, m):
        self.warnings.append(m)

    def note(self, m):
        self.notes.append(m)


def check_value(cat, kind, j, v, where, rep):
    d = cat.effects[kind].dials[j]
    name = f"{where} {cat.effects[kind].name} › {d.name}"
    if not math.isfinite(v):
        rep.error(f"{name}: {v} is not a number")
        return d.default
    if v < d.min or v > d.max:
        clamped = min(max(v, d.min), d.max)
        rep.error(f"{name}: {num(v)} is outside {num(d.min)}…{num(d.max)} (CrankUp would quietly use {num(clamped)})")
        return clamped
    if d.labels and not float(v).is_integer():
        rep.error(f"{name}: a choice must be a whole number 0…{len(d.labels) - 1}, not {num(v)}")
    return v


def parse_level(text, rep, where):
    try:
        m = float(text if text is not None else "-6")
    except ValueError:
        m = float("nan")
    if not (math.isfinite(m) and -60 <= m <= 6):
        rep.error(f"{where}: master {text!r} must be a number from -60 to 6 dB")
        return -6.0
    return m


def parse_pedal(cat, e, live, where, rep):
    try:
        kind = int(e.get("kind", ""))
    except ValueError:
        kind = -1
    if not 0 <= kind < len(cat.effects):
        rep.error(f"{where}: unknown effect kind {e.get('kind')!r} (0…{len(cat.effects) - 1})")
        return None
    eff = cat.effects[kind]
    raw = []
    for v in e.findall("value"):
        try:
            raw.append(float((v.text or "").strip()))
        except ValueError:
            rep.error(f"{where} {eff.name}: value {v.text!r} is not a number")
            raw.append(float("nan"))
    if len(raw) > len(eff.dials):
        rep.error(f"{where} {eff.name}: {len(raw)} values for {len(eff.dials)} controls; CrankUp ignores the extra ones")
    if len(raw) < len(eff.dials):
        missing = ", ".join(d.name for d in eff.dials[len(raw):])
        rep.warn(f"{where} {eff.name}: no value for {missing}; CrankUp uses the default")
    values = [check_value(cat, kind, j, raw[j], where, rep) if j < len(raw) else d.default for j, d in enumerate(eff.dials)]
    p = Pedal(kind, values, (e.get("on") or "true").lower() != "false")
    for sc in e.findall("scene"):
        try:
            index = int(sc.get("index", ""))
        except ValueError:
            index = -1
        if not 0 <= index < 4 or index == live:
            rep.error(f"{where} {eff.name}: scene index {sc.get('index')!r} must be 0…3 and not the live scene")
            continue
        if live is None:
            rep.error(f"{where} {eff.name}: a pedal inside a separate scene cannot hold scene settings of its own")
            continue
        try:
            nums = [float(x) for x in (sc.get("values") or "").split()]
        except ValueError:
            rep.error(f"{where} {eff.name}: scene {SCENES[index]} values {sc.get('values')!r} are not numbers")
            continue
        if len(nums) > len(eff.dials):
            rep.error(f"{where} {eff.name}: scene {SCENES[index]} has {len(nums)} values for {len(eff.dials)} controls")
        svals = [check_value(cat, kind, j, nums[j], f"{where} scene {SCENES[index]}", rep) if j < len(nums) else d.default
                 for j, d in enumerate(eff.dials)]
        p.stash[index] = ((sc.get("on") or "true").lower() != "false", svals)
    imp = e.find("impulse")
    if imp is not None:
        if kind != CAB:
            rep.error(f"{where}: only a Cabinet can hold an impulse")
        p.impulse = imp.get("name") or "Custom impulse"
    return p


def parse_rig(cat, text, rep):
    try:
        root = ET.fromstring(text)
    except ET.ParseError as e:
        rep.error(f"not well-formed XML: {e}")
        return None
    if root.tag not in ("crankup", "copperline") or root.get("version") != "1":
        rep.error('the root must be <crankup version="1" …>')
        return None
    name = (root.get("name") or "My Preset").strip()
    if not root.get("name"):
        rep.warn('no name: CrankUp calls it "My Preset"')
    if len(name) > NAME_LIMIT:
        rep.warn(f"the name is cut to {NAME_LIMIT} characters")
    rig = Rig(name[:NAME_LIMIT], parse_level(root.get("master"), rep, "preset"))
    if root.get("master") is None:
        rep.warn("no master: CrankUp uses -6 dB")
    desc = (root.get("description") or "").strip()
    if len(desc) > DESCRIPTION_LIMIT:
        rep.warn(f"the description is {len(desc)} characters; CrankUp keeps the first {DESCRIPTION_LIMIT}")
    rig.description = desc[:DESCRIPTION_LIMIT]
    if root.get("tempo") is not None:
        try:
            t = float(root.get("tempo"))
        except ValueError:
            t = float("nan")
        if not (math.isfinite(t) and 20 <= t <= 320):
            rep.error(f"tempo {root.get('tempo')!r} must be 20…320 BPM")
        else:
            rig.tempo = t
    if root.get("scene") is not None:
        if root.get("scene") not in ("0", "1", "2", "3"):
            rep.error(f"scene {root.get('scene')!r} must be 0…3")
        else:
            rig.scene = int(root.get("scene"))
    elements = root.findall("pedal")
    if len(elements) > LIMIT:
        rep.error(f"{len(elements)} effects; a chain holds at most {LIMIT}")
    rig.separate = root.get("separate") == "true"
    where = f"scene {SCENES[rig.scene]}:" if rig.separate else "chain:"
    rig.pedals = [p for p in (parse_pedal(cat, e, None if rig.separate else rig.scene, where, rep) for e in elements) if p]
    for child in root:
        if child.tag not in ("pedal", "scene"):
            rep.warn(f"<{child.tag}> is not part of the format and is ignored")
    if rig.separate:
        rig.scene_name = (root.get("sceneName") or rig.name)[:NAME_LIMIT]
        for sc in root.findall("scene"):
            try:
                index = int(sc.get("index", ""))
            except ValueError:
                index = -1
            if not 0 <= index < 4 or index == rig.scene or index in rig.sounds:
                rep.error(f"<scene index={sc.get('index')!r}>: must be 0…3, not the live scene, and appear once")
                continue
            chain = sc.findall("pedal")
            if len(chain) > LIMIT:
                rep.error(f"scene {SCENES[index]}: more than {LIMIT} effects")
            pedals = [p for p in (parse_pedal(cat, e, None, f"scene {SCENES[index]}:", rep) for e in chain) if p]
            rig.sounds[index] = Sound((sc.get("name") or rig.name)[:NAME_LIMIT], parse_level(sc.get("master"), rep, f"scene {SCENES[index]}"), pedals)
    elif root.findall("scene"):
        rep.error('<scene> elements at the top only count with separate="true"; put per-scene values inside each <pedal>')
    return rig


# ---------------------------------------------------------------------------------------------
# Building from a spec


def set_value(cat, eff, dial_key, value, where):
    d = next((d for d in eff.dials if norm(d.name) == norm(dial_key)), None)
    if d is None:
        raise SystemExit(f"{where}: {eff.name} has no control {dial_key!r}; its controls are: {', '.join(x.name for x in eff.dials)}")
    j = eff.dials.index(d)
    if d.labels and isinstance(value, str):
        key = norm(value)
        key = ENHARMONIC.get(key, key)
        options = [norm(x) for x in d.labels]
        if key not in options:
            raise SystemExit(f"{where}: {eff.name} › {d.name} {value!r} is not one of: {' | '.join(d.labels)}")
        return j, float(options.index(key))
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise SystemExit(f"{where}: {eff.name} › {d.name} needs a number{' or one of: ' + ' | '.join(d.labels) if d.labels else ''}, not {value!r}")
    v = float(value)
    if not (d.min <= v <= d.max):
        raise SystemExit(f"{where}: {eff.name} › {d.name} {num(v)} is outside {num(d.min)}…{num(d.max)} {d.unit}".rstrip())
    if d.labels and not v.is_integer():
        raise SystemExit(f"{where}: {eff.name} › {d.name} must be a whole number")
    snapped = round(round((v - d.min) / d.step) * d.step + d.min, 6)
    if abs(snapped - v) > 1e-9 and not d.labels:
        print(f"note: {where} {eff.name} › {d.name} {num(v)} rounded to the control's step: {num(snapped)}", file=sys.stderr)
        v = min(max(snapped, d.min), d.max)
    return j, v


def build_pedal(cat, spec, where):
    if not isinstance(spec, dict) or "effect" not in spec:
        raise SystemExit(f'{where}: each chain entry needs "effect" (a name such as "Tube Amp", or a kind number)')
    eff = cat.effect_named(spec["effect"])
    if eff is None:
        raise SystemExit(f"{where}: unknown effect {spec['effect']!r}; run `effects` for the list")
    values = [d.default for d in eff.dials]
    given = set()
    for key, value in spec.items():
        if key in ("effect", "on", "comment", "why"):
            continue
        j, v = set_value(cat, eff, key, value, where)
        values[j] = v
        given.add(j)
    missing = [d.name for j, d in enumerate(eff.dials) if j not in given]
    if missing:
        print(f"note: {where} {eff.name}: default for {', '.join(missing)}", file=sys.stderr)
    return Pedal(eff.kind, values, bool(spec.get("on", True)))


def pedal_index(cat, chain, key, where):
    m = re.fullmatch(r"#(\d+)", str(key).strip())
    if m:
        i = int(m.group(1)) - 1
        if not 0 <= i < len(chain):
            raise SystemExit(f"{where}: {key} is not a position in the chain (1…{len(chain)})")
        return i
    eff = cat.effect_named(key)
    hits = [i for i, p in enumerate(chain) if eff and p.kind == eff.kind]
    if not hits:
        raise SystemExit(f"{where}: no {key!r} in the chain")
    if len(hits) > 1:
        raise SystemExit(f"{where}: the chain has {len(hits)} × {eff.name}; name it by position, such as \"#{hits[0] + 1}\"")
    return hits[0]


def scene_index(key, where):
    k = str(key).strip().upper()
    if k in ("A", "B", "C", "D"):
        return SCENES.index(k)
    if k in ("0", "1", "2", "3"):
        return int(k)
    raise SystemExit(f"{where}: scene {key!r} must be A, B, C or D")


def build(cat, spec):
    for key in spec:
        if key not in ("name", "description", "master", "tempo", "chain", "scenes", "separate", "sounds", "start", "comment"):
            raise SystemExit(f"unknown key {key!r} in the spec")
    if not spec.get("name"):
        raise SystemExit('the spec needs a "name"')
    rig = Rig(str(spec["name"]).strip()[:NAME_LIMIT], 0.0)
    rig.description = str(spec.get("description", "")).strip()
    if len(rig.description) > DESCRIPTION_LIMIT:
        raise SystemExit(f"the description has {len(rig.description)} characters; CrankUp keeps {DESCRIPTION_LIMIT}")
    rig.tempo = float(spec.get("tempo", 120))
    if not 20 <= rig.tempo <= 320:
        raise SystemExit("tempo must be 20…320 BPM")

    def level(v, where):
        v = float(v)
        if not -60 <= v <= 6:
            raise SystemExit(f"{where}: master must be -60…6 dB")
        return v

    if spec.get("separate"):
        sounds = spec.get("sounds")
        if not isinstance(sounds, dict) or not sounds:
            raise SystemExit('separate scenes need "sounds": {"A": {"name", "master", "chain"}, "B": …}')
        rig.separate = True
        rig.scene = scene_index(spec.get("start", "A"), "start")
        built = {}
        for key, s in sounds.items():
            i = scene_index(key, "sounds")
            chain = [build_pedal(cat, p, f"scene {SCENES[i]} #{n + 1}") for n, p in enumerate(s.get("chain", []))]
            if len(chain) > LIMIT:
                raise SystemExit(f"scene {SCENES[i]}: at most {LIMIT} effects")
            built[i] = Sound(str(s.get("name", rig.name))[:NAME_LIMIT], level(s.get("master", -1), f"scene {SCENES[i]}"), chain)
        if rig.scene not in built:
            raise SystemExit(f"the start scene {SCENES[rig.scene]} has no sound")
        live = built.pop(rig.scene)
        rig.pedals, rig.master, rig.scene_name = live.pedals, live.master, live.name
        rig.sounds = built
        if "chain" in spec or "scenes" in spec:
            raise SystemExit('with "separate": true, put each scene\'s chain in "sounds"')
        return rig

    rig.master = level(spec.get("master", -1), "preset")
    rig.pedals = [build_pedal(cat, p, f"chain #{n + 1}") for n, p in enumerate(spec.get("chain", []))]
    if len(rig.pedals) > LIMIT:
        raise SystemExit(f"at most {LIMIT} effects in a chain")
    rig.scene = scene_index(spec.get("start", "A"), "start")
    for key, changes in (spec.get("scenes") or {}).items():
        i = scene_index(key, "scenes")
        if i == rig.scene:
            raise SystemExit(f"scene {SCENES[i]} is the chain itself; change the chain instead")
        where = f"scene {SCENES[i]}"
        state = [(p.on, list(p.values)) for p in rig.pedals]
        for ref, change in (changes or {}).items():
            k = pedal_index(cat, rig.pedals, ref, where)
            eff = cat.effects[rig.pedals[k].kind]
            on, values = state[k]
            for dial_key, value in change.items():
                if dial_key == "on":
                    on = bool(value)
                    continue
                j, v = set_value(cat, eff, dial_key, value, where)
                values[j] = v
            state[k] = (on, values)
        for p, s in zip(rig.pedals, state):
            p.stash[i] = s
    return rig


# ---------------------------------------------------------------------------------------------
# Sound-design checks


def lint(cat, sound, label, rep, tempo):
    chain = [p for p in sound.pedals]
    kinds = [p.kind for p in chain if p.on]
    names = cat.effects
    first = {}
    for i, p in enumerate(chain):
        if p.on:
            first.setdefault(p.kind, i)
    pos = lambda ks: [i for i, p in enumerate(chain) if p.on and p.kind in ks]
    amps = pos(AMPS)
    cabs = pos({CAB})
    tag = f"{label}:"
    if not kinds:
        rep.warn(f"{tag} every effect is off or the chain is empty: this is the dry guitar")
        return
    for a in amps:
        if not [c for c in cabs if c > a]:
            rep.warn(f"{tag} {names[chain[a].kind].name} at #{a + 1} has no Cabinet after it: it will sound fizzy and thin, like an amp without a speaker")
    for c in cabs:
        if amps and c < amps[0]:
            rep.warn(f"{tag} Cabinet at #{c + 1} comes before the amp; it belongs right after it")
    if cabs and not amps:
        drive = pos(DRIVES)
        if not drive:
            rep.note(f"{tag} a Cabinet without an amp gives a clean, direct-to-desk sound; fine if that is the aim")
    if len(amps) > 1:
        rep.warn(f"{tag} two amps in one chain; use one amp and boost or drive pedals in front of it")
    if amps:
        a0 = amps[0]
        for i in pos(DRIVES | {BOOST, OCTAVER, WAH, AUTOWAH, COMP}):
            if i > a0 and chain[i].kind in DRIVES | {OCTAVER, WAH, AUTOWAH}:
                rep.warn(f"{tag} {names[chain[i].kind].name} at #{i + 1} sits after the amp; drives, wahs and the octaver go in front of it")
        for i in pos(TIME):
            if i < a0:
                rep.warn(f"{tag} {names[chain[i].kind].name} at #{i + 1} is in front of the amp: its echoes and tail get distorted; put it after the Cabinet")
        for i in pos({HARMONIZER}):
            if i < a0:
                rep.note(f"{tag} the Harmonizer at #{i + 1} is in front of the amp; after the amp and cabinet it sounds like a second guitarist")
    for i in pos({OCTAVER}):
        if any(j < i for j in pos(DRIVES | AMPS)):
            rep.warn(f"{tag} the Octaver at #{i + 1} follows a drive or amp; it tracks a clean signal, so put it first")
    for i in pos(TIME):
        later = [j for j in pos(DRIVES | AMPS | {COMP, STUDIO_COMP}) if j > i]
        if later and not amps:
            rep.warn(f"{tag} {names[chain[i].kind].name} at #{i + 1} feeds a drive or compressor; time effects go at the end")
    for i in pos({SWELL}):
        if any(j < i for j in pos(TIME)):
            rep.warn(f"{tag} Auto Swell at #{i + 1} comes after a delay or reverb, which then gets swelled too; put it before them")
    gate = pos({GATE})
    heavy = []
    for i, p in enumerate(chain):
        if not p.on:
            continue
        v = p.values
        if p.kind == TUBE_AMP and (v[0] >= 4 or v[1] >= 6.5):
            heavy.append(i)
        elif p.kind == AMP_HEAD and v[0] >= 28:
            heavy.append(i)
        elif p.kind == DIST and v[0] >= 55:
            heavy.append(i)
        elif p.kind == FUZZ and v[0] >= 60:
            heavy.append(i)
    if heavy and not gate:
        rep.warn(f"{tag} high gain without a Noise Gate: it will hiss between phrases (see idle noise below)")
    for g in gate:
        if heavy and g > heavy[0]:
            rep.note(f"{tag} the Noise Gate at #{g + 1} is after the gain; first in the chain it closes on the guitar's own noise more cleanly")
    for i, p in enumerate(chain):
        if not p.on:
            continue
        v, n = p.values, names[p.kind].name
        if p.kind in DELAYS:
            fb = v[1] if p.kind == TAPE else v[2]
            mix = v[2] if p.kind == TAPE else v[3]
            if fb > 70:
                rep.warn(f"{tag} {n} feedback {num(fb)}% builds into a runaway wash; 15–45% for most parts")
            if mix > 45:
                rep.note(f"{tag} {n} mix {num(mix)}% puts the echoes level with the guitar; 15–30% for most parts, more only for ambient pads")
        if p.kind in REVERBS:
            mix = v[2] if p.kind == ROOM else v[3] if p.kind in (PLATE, SPRING) else v[7]
            if mix > 45 and p.kind != SPRING:
                rep.note(f"{tag} {n} mix {num(mix)}% is very wet; 10–25% keeps a part clear")
        if p.kind == DELAY and int(v[1]) > 0:
            ms = SYNC_BEATS[int(v[1])] * 60000 / tempo
            rep.note(f"{tag} {n} follows the tempo: {names[DELAY].dials[1].labels[int(v[1])]} at {num(tempo)} BPM = {ms:.0f} ms")
        if p.kind == TUBE_AMP and v[6] > 6:
            rep.note(f"{tag} Tube Amp master {num(v[6])} dB is high; check the hot peak below")
        if p.kind == WAH and v[0] in (0, 100):
            rep.note(f"{tag} the Wah sits at the end of its sweep; map Position to an expression pedal or park it between 30 and 70%")
        if p.kind == VOLUME and v[0] < 100 and not any(q.kind == VOLUME for q in chain[:i]):
            rep.note(f"{tag} the Volume Pedal is at {num(v[0])}%; it starts quieter until the player moves it")
        if p.kind == HARMONIZER:
            rep.note(f"{tag} the Harmonizer is set to {names[HARMONIZER].dials[0].show(v[0])} {names[HARMONIZER].dials[1].show(v[1])}: tell the player the song must be in that key")
    if sound.master > 0:
        rep.warn(f"{tag} master {num(sound.master)} dB boosts after the chain; keep it at 0 or below and make up level in the amp or a boost")


# ---------------------------------------------------------------------------------------------
# Measuring


def cache_dir():
    base = os.environ.get("XDG_CACHE_HOME") or (os.environ.get("LOCALAPPDATA") if os.name == "nt" else None) or str(Path.home() / ".cache")
    return Path(base) / "crankup-presets"


def fingerprint(repo):
    h = hashlib.sha1()
    for p in sorted((repo / "engine").glob("*.hpp")) + [repo / "engine" / "tests" / "preset_probe.cpp", repo / "shared" / "catalog.xml"]:
        h.update(p.read_bytes())
    return h.hexdigest()[:12]


def probe(repo):
    src = repo / "engine" / "tests" / "preset_probe.cpp"
    if not src.is_file():
        print("cannot measure: engine/tests/preset_probe.cpp is missing from this checkout", file=sys.stderr)
        return None
    out = cache_dir() / fingerprint(repo) / ("preset_probe.exe" if os.name == "nt" else "preset_probe")
    if out.is_file():
        return out
    cxx = [c for c in (os.environ.get("CXX"), "clang++", "g++", "c++") if c and shutil.which(c)]
    if not cxx:
        print("cannot measure: no C++ compiler (clang++ or g++); set CXX", file=sys.stderr)
        return None
    out.parent.mkdir(parents=True, exist_ok=True)
    print(f"compiling the engine probe with {cxx[0]} (once)…", file=sys.stderr)
    r = subprocess.run([cxx[0], "-std=c++17", "-O2", str(src), "-o", str(out)], capture_output=True, text=True)
    if r.returncode != 0:
        print("cannot measure: the probe did not compile:\n" + r.stderr[-2000:], file=sys.stderr)
        return None
    return out


def effective(p, tempo):
    v = list(p.values)
    if p.kind == DELAY and int(round(v[1])) > 0:
        v[0] = min(max(SYNC_BEATS[int(round(v[1]))] * 60000.0 / max(tempo, 20.0), 10.0), 2000.0)
    return v


def measure(repo, rigs, tempo=120.0):
    """rigs: list of (index, master, pedals). Returns {index: metrics}."""
    exe = probe(repo)
    if exe is None:
        return None
    work = cache_dir() / "work"
    work.mkdir(parents=True, exist_ok=True)
    tag = f"{os.getpid()}"
    inp, outp = work / f"rigs-{tag}.txt", work / f"levels-{tag}.csv"
    lines = []
    for index, master, pedals in rigs:
        live = [p for p in pedals if p.on]
        lines.append(f"{index} {num(master)} {len(live)}")
        for p in live:
            v = effective(p, tempo) + [0.0] * 8
            lines.append(" ".join([str(p.kind)] + [num(x) for x in v[:8]]))
    inp.write_text("\n".join(lines) + "\n")
    r = subprocess.run([str(exe), str(inp), str(outp)], capture_output=True, text=True)
    if r.returncode != 0:
        print(f"the probe failed ({r.returncode}): {r.stderr.strip()}", file=sys.stderr)
        return None
    result = {}
    with open(outp, newline="") as f:
        for row in csv.DictReader(f):
            result[int(row["index"])] = {k: float(v) for k, v in row.items() if k != "index"}
    for f in (inp, outp):
        try:
            f.unlink()
        except OSError:
            pass
    return result


def tone_rigs(cat):
    """Every factory tone's sounds as probe rigs: index = tone * 4 + scene."""
    rigs, names = [], {}
    for t, tone in enumerate(cat.tones):
        if not tone.pedals:
            continue
        rigs.append((t * 4, tone.master, [Pedal(k, pad(cat, k, v)) for k, v in tone.pedals]))
        names[t * 4] = (tone, tone.scene_name or tone.name)
        for index, name, master, pedals in tone.scenes:
            rigs.append((t * 4 + index, master, [Pedal(k, pad(cat, k, v)) for k, v in pedals]))
            names[t * 4 + index] = (tone, name)
    return rigs, names


def pad(cat, kind, values):
    dials = cat.effects[kind].dials
    return [values[j] if j < len(values) else d.default for j, d in enumerate(dials)]


def reference_metrics(repo, cat):
    path = cache_dir() / fingerprint(repo) / "factory.json"
    if path.is_file():
        data = json.loads(path.read_text())
        return {int(k): v for k, v in data.items()}
    rigs, _ = tone_rigs(cat)
    print(f"measuring the {len(rigs)} factory sounds (once)…", file=sys.stderr)
    m = measure(repo, rigs)
    if m is None:
        return None
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(m))
    return m


def derived(m):
    """Readable figures from one probe row."""
    return {
        "loud": m["normal_rms"],
        "hot": m["hot_peak"],
        "touch": m["normal_rms"] - m["soft_rms"],
        "muted": m["muted_rms"] - m["normal_rms"],
        "lead": m["lead_rms"] - m["normal_rms"],
        "tail": m["tail_rms"] - m["normal_rms"],
        "late": m["late_rms"] - m["normal_rms"],
        "width": m["width"],
        "noise": m["idle_noise"],
        "bands": [m["b40"], m["b100"], m["b250"], m["b600"], m["b1k5"], m["b3k5"], m["b7k"]],
    }


def fmt_db(x, width=6):
    if x <= -95:
        return "—".rjust(width)
    return f"{x:+.1f}".rjust(width) if x > 0 else f"{x:.1f}".rjust(width)


HEADER = "                         RMS   hot pk  touch  muted   lead   tail   late  width  noise │ " + " ".join(b.rjust(5) for b in BANDS)


def row(label, d):
    cells = [fmt_db(d["loud"]), fmt_db(d["hot"]), f"{d['touch']:6.1f}", fmt_db(d["muted"]), fmt_db(d["lead"]),
             fmt_db(d["tail"]), fmt_db(d["late"]), fmt_db(d["width"]), fmt_db(d["noise"])]
    bands = " ".join(f"{b:5.1f}" for b in d["bands"])
    return f"{label[:22]:22} " + " ".join(cells) + " │ " + bands


LEGEND = """  RMS     loudness of the played part at normal picking (dBFS); the dry DI is -27.8
  hot pk  peak when the DI is played hard (dBFS); keep it at -5 or below, never above -3
  touch   how much quieter soft picking is (dB): ~11 clean and dynamic, 5–8 crunch, 1–4 compressed or high gain
  muted   palm-muted gallop against the whole (dB); lead: the single-note line against the whole
  tail    level 0.06–0.8 s after the last note stops (dB, against RMS); late: 2–3 s after. — means silent
  width   side against middle (dB): — mono, about -20 subtle, -10 wide, -5 very wide
  noise   output with only pickup hiss going in (dBFS, input hiss -72); — gated. Above -55 asks for a gate
  bands   each band's share of the spectrum (dB): 40, 100, 250, 600 Hz, 1.5, 3.5, 7 kHz upwards"""


def nearest(refs, names, d, count=3):
    scored = []
    for index, m in refs.items():
        r = derived(m)
        dist = sum((a - b) ** 2 for a, b in zip(r["bands"], d["bands"])) + 2 * (r["touch"] - d["touch"]) ** 2
        scored.append((dist, index))
    scored.sort()
    return [i for _, i in scored[:count]]


# ---------------------------------------------------------------------------------------------
# Commands


def describe_pedal(cat, p, n):
    eff = cat.effects[p.kind]
    parts = [f"{d.name} {d.show(v)}" for d, v in zip(eff.dials, p.values)]
    off = "" if p.on else "  [off]"
    imp = f"  [impulse: {p.impulse}]" if p.impulse else ""
    return f"  {n:>2}. {eff.name}{off}{imp} — " + " · ".join(parts)


def cmd_check(args, repo, cat):
    path = Path(args.file)
    rep = Report()
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        sys.exit(f"cannot read {path}: {e}")
    if path.suffix.lower() not in (".crankup", ".copper"):
        rep.warn("the file should end in .crankup")
    rig = parse_rig(cat, text, rep)
    roles = {}
    for r in args.role or []:
        if ":" in r:
            s, role = r.split(":", 1)
            roles[scene_index(s, "--role")] = role.strip().lower()
        else:
            roles[None] = r.strip().lower()
    for role in roles.values():
        if role not in ROLES:
            sys.exit(f"--role must be one of {', '.join(ROLES)} (optionally per scene, such as B:lead)")
    if rig is None:
        print(f"✗ {path.name}: cannot be opened by CrankUp")
        for e in rep.errors:
            print(f"  ERROR {e}")
        return 1
    print(f"{path.name}: “{rig.name}”, master {num(rig.master)} dB, tempo {num(rig.tempo)} BPM, "
          + ("separate presets per scene" if rig.separate else "one chain") + f", opens in scene {SCENES[rig.scene]}")
    if rig.description:
        print(f"  description: {rig.description}")
    used = rig.used_scenes()
    sounds = {i: rig.scene_sound(i) for i in used}
    for i in used:
        s = sounds[i]
        title = f"Scene {SCENES[i]}" + (f" “{s.name}”, master {num(s.master)} dB" if rig.separate else "")
        print(f"\n{title}:")
        for n, p in enumerate(s.pedals, 1):
            print(describe_pedal(cat, p, n))
        if not s.pedals:
            print("  (empty chain: the dry guitar)")
        lint(cat, s, f"scene {SCENES[i]}", rep, rig.tempo)
    if any(p.impulse for s in sounds.values() for p in s.pedals):
        rep.note("a custom impulse is measured as the built-in cabinet chosen by Speaker and Mic")
    if len(used) == 1 and not rig.separate and args.scenes_expected:
        rep.warn("no scenes: every scene plays the same chain")
    status = 1 if rep.errors else 0
    measured = None
    if not rep.errors and not args.no_measure:
        measured = measure(repo, [(i, sounds[i].master, sounds[i].pedals) for i in used], rig.tempo)
    if measured:
        print("\nMeasured on the engine with a modelled guitar DI:")
        print(HEADER)
        for i in used:
            d = derived(measured[i])
            print(row(f"Scene {SCENES[i]}" + (f" {sounds[i].name}" if rig.separate else ""), d))
        refs = None
        if args.ref or not args.no_compare:
            refs = reference_metrics(repo, cat)
        if refs:
            _, names = tone_rigs(cat)
            chosen = []
            for r in args.ref or []:
                hits = cat.tones_named(r)
                if not hits:
                    rep.warn(f"--ref {r!r}: no factory tone by that name (see `refs`)")
                for t in hits[:2]:
                    chosen.append(cat.tones.index(t) * 4)
            if chosen:
                print("Your references:")
                for index in chosen:
                    if index in refs:
                        print(row(names[index][1], derived(refs[index])))
            if not args.no_compare:
                print("Closest factory sounds (by tone and touch):")
                seen = set(chosen)
                for i in used:
                    for index in nearest(refs, names, derived(measured[i])):
                        if index in seen:
                            continue
                        seen.add(index)
                        tone, name = names[index]
                        print(row(name, derived(refs[index])) + f"   ({tone.bank})")
        print(LEGEND)
        for i in used:
            d = derived(measured[i])
            role = roles.get(i, roles.get(None))
            label = f"scene {SCENES[i]}"
            if d["hot"] > HOT_PEAK_FAIL:
                rep.error(f"{label}: hot peak {d['hot']:.1f} dBFS clips the output stage (limit -3); lower the master or the amp's master")
            elif d["hot"] > HOT_PEAK_AIM:
                rep.warn(f"{label}: hot peak {d['hot']:.1f} dBFS leaves under 2 dB of headroom (aim for -5 or lower)")
            if not BUDGET[0] <= d["loud"] <= BUDGET[1]:
                rep.error(f"{label}: RMS {d['loud']:.1f} dBFS is outside {BUDGET[0]:.0f}…{BUDGET[1]:.0f}; it will jump out or vanish next to other presets")
            if role:
                target = ROLES[role]
                off = d["loud"] - target
                text = f"{label}: RMS {d['loud']:.1f} against {target:.1f} for a {role} sound ({off:+.1f} dB)"
                fix = ("; move the master by that much" if rig.separate or len(used) == 1 else
                       "; move this scene's Tube Amp Master or a Clean Boost on in this scene (the preset master moves every scene)")
                if abs(off) > 2:
                    rep.error(text + fix)
                elif abs(off) > 1:
                    rep.warn(text + fix)
                else:
                    rep.note(text)
            if d["noise"] > -55:
                rep.warn(f"{label}: idle noise {d['noise']:.1f} dBFS: add a Noise Gate first in the chain or raise its threshold")
        if len(used) > 1:
            louds = [derived(measured[i])["loud"] for i in used]
            if max(louds) - min(louds) > 4:
                rep.warn(f"the scenes differ by {max(louds) - min(louds):.1f} dB in loudness; more than 3–4 dB makes a switch jump")
    elif not rep.errors and not args.no_measure:
        rep.warn("not measured (see above); levels are unchecked")
    print()
    for e in rep.errors:
        print(f"  ERROR {e}")
    for w in rep.warnings:
        print(f"  WARN  {w}")
    for n in rep.notes:
        print(f"  note  {n}")
    print(("✗ fix the errors above" if rep.errors else "✓ CrankUp opens it" + (" and the levels are in range" if measured else "")))
    return 1 if rep.errors else status


def cmd_build(args, repo, cat):
    spec_text = Path(args.spec).read_text(encoding="utf-8")
    try:
        spec = json.loads(spec_text)
    except json.JSONDecodeError as e:
        sys.exit(f"{args.spec}: not valid JSON: {e}")
    rig = build(cat, spec)
    out = Path(args.output) if args.output else Path(args.spec).with_suffix(".crankup")
    if out.suffix.lower() != ".crankup":
        sys.exit("the output file must end in .crankup")
    text = to_xml(rig)
    rep = Report()
    back = parse_rig(cat, text, rep)
    if rep.errors or back is None:
        sys.exit("internal error: the written preset does not read back: " + "; ".join(rep.errors))
    out.write_text(text, encoding="utf-8")
    print(f"wrote {out}  ({len(rig.used_scenes())} scene{'s' if len(rig.used_scenes()) > 1 else ''}); now run: check {out}")
    return 0


def usage_stats(cat):
    stats = {e.kind: [] for e in cat.effects}
    for t in cat.tones:
        for chain in [t.pedals] + [s[3] for s in t.scenes]:
            for k, v in chain:
                stats[k].append((t.name, pad(cat, k, v)))
    return stats


def cmd_effects(args, repo, cat):
    from effect_notes import NOTES  # noqa: E402  (kept beside this script)
    stats = usage_stats(cat)
    chosen = cat.effects
    if args.which:
        e = cat.effect_named(args.which)
        if e is None:
            sys.exit(f"unknown effect {args.which!r}")
        chosen = [e]
    md = args.markdown
    if md and not args.which:
        print("# CrankUp effects\n")
        print("Generated by `scripts/crankup_preset.py effects --markdown` from `shared/catalog.xml` and "
              "`scripts/effect_notes.py`; regenerate it rather than editing it.\n")
        print("Controls are listed in the order their `<value>`s are written in a `<pedal>`. A choice is "
              "written as the number before its label. \"Factory tones use\" is the range of values in the "
              f"{len(cat.tones) - 1} factory tones, a good first guide to the sweet spots.\n")
    for e in chosen:
        uses = stats[e.kind]
        if md:
            print(f"## {e.name} (kind {e.kind}, {e.group})\n")
            print(f"{e.about}\n")
            print("| # | Control | Range | Default | Factory tones use |")
            print("|---|---|---|---|---|")
        else:
            print(f"\n[{e.kind}] {e.name} — {e.group}\n    {e.about}")
        for j, d in enumerate(e.dials):
            if d.labels:
                rng = " / ".join(f"{i} {l}" for i, l in enumerate(d.labels))
                default = d.labels[int(d.default)]
            else:
                rng = f"{num(d.min)} … {num(d.max)} {d.unit}".rstrip() + (f", step {num(d.step)}" if d.step != 1 else "") + (" (log)" if d.log else "")
                default = d.show(d.default)
            vals = sorted(u[1][j] for u in uses)
            if not vals:
                used = "—"
            elif d.labels:
                counts = {}
                for v in vals:
                    counts[d.labels[int(v)]] = counts.get(d.labels[int(v)], 0) + 1
                used = ", ".join(f"{k} ×{c}" for k, c in sorted(counts.items(), key=lambda x: -x[1]))
            else:
                mid = vals[len(vals) // 2]
                used = f"{num(vals[0])} … {num(vals[-1])}, median {num(mid)}" if len(vals) > 1 else num(vals[0])
            if md:
                print(f"| {j + 1} | {d.name} | {rng} | {default} | {used} |")
            else:
                print(f"    {j + 1}. {d.name}: {rng}; default {default}; factory {used}")
        note = NOTES.get(e.kind)
        names = sorted({u[0] for u in uses})
        if md:
            print()
            if note:
                print(note.strip() + "\n")
            listed = ", ".join(names[:12]) + (", …" if len(names) > 12 else ".")
            print(f"In {len(names)} factory tone{'s' if len(names) != 1 else ''}" + (f": {listed}" if names else ".") + "\n")
        else:
            if note:
                for line in note.strip().splitlines():
                    print(f"    {line}")
            print(f"    in {len(names)} factory tones" + (": " + ", ".join(names[:8]) + (" …" if len(names) > 8 else "") if names else ""))
    return 0


def cmd_refs(args, repo, cat):
    refs = None if args.no_measure else reference_metrics(repo, cat)
    rigs, names = tone_rigs(cat)
    shown = 0
    if refs:
        print(HEADER)
    for index, master, pedals in rigs:
        tone, name = names[index]
        if args.bank and norm(args.bank) not in norm(tone.bank):
            continue
        if args.name and norm(args.name) not in norm(tone.name) and norm(args.name) not in norm(name):
            continue
        shown += 1
        label = name if name == tone.name else f"{tone.name} › {name}"
        chain = " › ".join(cat.effects[p.kind].name for p in pedals)
        if refs:
            print(row(label, derived(refs[index])))
            print(f"    {tone.bank} · master {num(master)} · {chain}")
        else:
            print(f"{label} ({tone.bank}) · master {num(master)} · {chain}")
        if args.full:
            if tone.hint and index % 4 == 0:
                print(f"    “{tone.hint}”")
            for n, p in enumerate(pedals, 1):
                print("  " + describe_pedal(cat, p, n))
    if refs:
        print(LEGEND)
    if not shown:
        print("no factory tone matches")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--repo", help="path of a CrankUp checkout (default: found from here or CRANKUP_REPO)")
    sub = ap.add_subparsers(dest="cmd", required=True)
    e = sub.add_parser("effects", help="the effects, their controls and the values factory tones use")
    e.add_argument("which", nargs="?", help="one effect, by name or kind")
    e.add_argument("--markdown", action="store_true")
    r = sub.add_parser("refs", help="factory tones with chains and measurements")
    r.add_argument("--bank")
    r.add_argument("--name")
    r.add_argument("--full", action="store_true", help="also every control value and the tone's playing hint")
    r.add_argument("--no-measure", action="store_true")
    b = sub.add_parser("build", help="write a .crankup from a JSON spec")
    b.add_argument("spec")
    b.add_argument("-o", "--output")
    c = sub.add_parser("check", help="validate, decode, lint and measure a .crankup")
    c.add_argument("file")
    c.add_argument("--role", action="append", help=f"loudness target: {', '.join(ROLES)}; per scene as B:lead (repeatable)")
    c.add_argument("--ref", action="append", help="a factory tone to compare with (repeatable)")
    c.add_argument("--no-measure", action="store_true", help="only validate and lint")
    c.add_argument("--no-compare", action="store_true", help="skip the closest factory sounds")
    c.add_argument("--scenes-expected", action="store_true", help="warn when the preset has no scenes")
    args = ap.parse_args()
    repo = find_repo(args.repo)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    cat = Catalog(repo / "shared" / "catalog.xml")
    sys.exit({"check": cmd_check, "build": cmd_build, "effects": cmd_effects, "refs": cmd_refs}[args.cmd](args, repo, cat))


if __name__ == "__main__":
    main()
