# Generates the two-tone theme tokens in Sources/CrankUp/Theme.swift from a background hue and two accents.
#   python3 macos/themes.py           prints the Swift `static let ...Tokens` lines
#   python3 macos/themes.py --check   prints the contrast of every accent and text colour on its surface
import colorsys, sys, math, re
LONG = {"reef"}  # themes whose gradient goes the long way round the colour wheel

def hexrgb(h): return tuple(int(h[i:i+2], 16) / 255 for i in (0, 2, 4))
def rgbhex(c): return ''.join(f'{max(0, min(255, round(x * 255))):02X}' for x in c)
def hsl(h, s, l):  # h in degrees, s/l in 0..1
    return rgbhex(colorsys.hls_to_rgb(h / 360, l, s))
def lum(h):
    c = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in hexrgb(h)]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
def contrast(a, b):
    la, lb = lum(a), lum(b); return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
def mix(a, b, t):
    ca, cb = hexrgb(a), hexrgb(b); return rgbhex(tuple(x + (y - x) * t for x, y in zip(ca, cb)))
def toward(color, bg, target, dark):
    # Lightens (dark themes) or darkens (light themes) a colour until it reaches the target contrast.
    h, l, s = colorsys.rgb_to_hls(*hexrgb(color))
    for _ in range(80):
        c = rgbhex(colorsys.hls_to_rgb(h, l, s))
        if contrast(c, bg) >= target: return c
        l = min(1, l + 0.01) if dark else max(0, l - 0.01)
    return rgbhex(colorsys.hls_to_rgb(h, l, s))

def lin(c): return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
def gam(c): c = max(0, min(1, c)); return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
def oklab(h):
    r, g, b = (lin(x) for x in hexrgb(h))
    l = (0.4122214708*r + 0.5363325363*g + 0.0514459929*b) ** (1/3); m = (0.2119034982*r + 0.6806995451*g + 0.1073969566*b) ** (1/3)
    s = (0.0883024619*r + 0.2817188376*g + 0.6299787005*b) ** (1/3)
    return (0.2104542553*l + 0.7936177850*m - 0.0040720468*s, 1.9779984951*l - 2.4285922050*m + 0.4505937099*s, 0.0259040371*l + 0.7827717662*m - 0.8086757660*s)
def rgb(L, A, B):
    l = (L + 0.3963377774*A + 0.2158037573*B) ** 3; m = (L - 0.1055613458*A - 0.0638541728*B) ** 3; s = (L - 0.0894841775*A - 1.2914855480*B) ** 3
    return rgbhex((gam(4.0767416621*l - 3.3077115913*m + 0.2309699292*s), gam(-1.2684380046*l + 2.6097574011*m - 0.3413193965*s), gam(-0.0041960863*l - 0.7034186147*m + 1.7076147010*s)))
def mid(a, b, long=False):
    La, Aa, Ba = oklab(a); Lb, Ab, Bb = oklab(b)
    ca, cb = math.hypot(Aa, Ba), math.hypot(Ab, Bb); ha, hb = math.atan2(Ba, Aa), math.atan2(Bb, Ab)
    d = (hb - ha + math.pi) % (2 * math.pi) - math.pi
    if long: d = d - math.copysign(2 * math.pi, d)
    h = ha + d / 2; c = max(ca, cb) * 0.95; L = (La + Lb) / 2
    return rgb(L, c * math.cos(h), c * math.sin(h))

def hue(h):
    _, a, b = oklab(h); return math.degrees(math.atan2(b, a)) % 360
def apart(h, ref):
    d = abs(hue(h) - hue(ref)) % 360; return min(d, 360 - d)
def meterColour(t):
    # Quiet meter segments must not look like clipping: use whichever theme colour sits furthest from red.
    picks = [t['accent2'], t['accentMid'], t['accent']]
    best = max(picks, key=lambda c: min(apart(c, 'E5242B'), apart(c, t['clip'])))
    return best if min(apart(best, 'E5242B'), apart(best, t['clip'])) > 28 else t['ink2']

def dark(name, hue, sat, a1, a2, clip='FF4D5E'):
    t = {}
    t['paper'] = hsl(hue, sat, 0.075); t['surface'] = hsl(hue, sat, 0.11); t['raised'] = hsl(hue, sat * 0.95, 0.165)
    t['well'] = hsl(hue, sat * 0.9, 0.14); t['line'] = hsl(hue, sat * 0.75, 0.21)
    t['ink'] = hsl(hue, 0.30, 0.94); t['ink2'] = hsl(hue, 0.22, 0.74); t['ink3'] = hsl(hue, 0.16, 0.52)
    t['accent'] = toward(a1, t['surface'], 5.0, True); t['accent2'] = toward(a2, t['surface'], 4.5, True)
    t['accentMid'] = mid(t['accent'], t['accent2'], name in LONG)
    t['accentSoft'] = mix(t['surface'], t['accent'], 0.22)
    t['clip'] = clip; t['onInk'] = t['surface']
    t['onAccent'] = max([t['paper'], 'FFFFFF'], key=lambda c: contrast(c, t['accent']))
    t['disc'] = hsl(hue, sat * 0.85, 0.18); t['discEdge'] = hsl(hue, sat * 0.6, 0.31)
    t['shadow'] = '000000'; t['knob'] = t['ink']; t['meter'] = meterColour(t)
    return name, t

def light(name, hue, sat, a1, a2, clip='D7263D'):
    t = {}
    t['paper'] = hsl(hue, sat, 0.895); t['surface'] = hsl(hue, sat, 0.955); t['raised'] = hsl(hue, sat, 0.99)
    t['well'] = hsl(hue, sat * 0.9, 0.875); t['line'] = hsl(hue, sat * 0.55, 0.82)
    t['ink'] = hsl(hue, 0.35, 0.15); t['ink2'] = hsl(hue, 0.18, 0.37); t['ink3'] = hsl(hue, 0.12, 0.57)
    t['accent'] = toward(a1, t['surface'], 4.0, False); t['accent2'] = toward(a2, t['surface'], 3.6, False)
    t['accentMid'] = mid(t['accent'], t['accent2'], name in LONG)
    t['accentSoft'] = mix(t['surface'], t['accent'], 0.15)
    t['clip'] = clip; t['onInk'] = t['surface']
    t['onAccent'] = max(['FFFFFF', t['ink']], key=lambda c: contrast(c, t['accent']))
    t['disc'] = hsl(hue, sat, 0.975); t['discEdge'] = hsl(hue, sat * 0.45, 0.76)
    t['shadow'] = t['ink']; t['knob'] = 'FFFFFF'; t['meter'] = meterColour(t)
    return name, t

DARK = [  # case, title, background hue, saturation, accent, second accent
    ('aurora', 'Aurora', 200, 0.45, '3DF5A6', 'B07CFF'),
    ('sunset', 'Sunset', 300, 0.30, 'FF8A4C', 'FF4F9A'),
    ('lava', 'Lava', 8, 0.35, 'FF6A2B', 'FFC93C', 'FF2E63'),
    ('neon', 'Neon City', 248, 0.48, '22E4FF', 'FF3DCB'),
    ('jungle', 'Jungle', 150, 0.40, 'A8F04B', '2BD9B0'),
    ('galaxy', 'Galaxy', 265, 0.50, 'A970FF', '4CC9F0'),
    ('ember', 'Ember', 20, 0.18, 'FF5A4D', 'FFA043', 'FF2E63'),
    ('glacier', 'Glacier', 212, 0.38, '7FD8FF', 'C3B5FF'),
    ('bubblegum', 'Bubblegum', 320, 0.40, 'FF6FD8', '7AD7FF'),
    ('toxic', 'Toxic', 90, 0.30, 'B6FF2B', 'F5FF5C'),
    ('royal', 'Royal', 228, 0.55, 'FFC857', '6C8CFF'),
    ('peacock', 'Peacock', 186, 0.55, '16E0BD', '9B7BFF'),
    ('cherry', 'Cherry', 345, 0.40, 'FF3B6B', 'FFB38A', 'FFD23F'),
    ('solar', 'Solar Flare', 30, 0.30, 'FFD23F', 'FF5E3A', 'FF2E63'),
    ('vaporwave', 'Vaporwave', 270, 0.42, 'FF71CE', '01CDFE'),
]
LIGHT = [
    ('peach', 'Peach', 22, 0.85, 'E4572E', 'D6336C', 'A4161A'),
    ('mintLeaf', 'Mint Leaf', 152, 0.45, '0FA36B', '0E8FA3'),
    ('lilac', 'Lilac', 262, 0.60, '7B4DFF', '3B82F6'),
    ('sky', 'Sky', 208, 0.75, '1E6FFF', '00A7C4'),
    ('lemon', 'Lemon Lime', 52, 0.85, '3BA315', 'D98E04'),
    ('reef', 'Coral Reef', 180, 0.45, '0A9396', 'F2545B', 'B5179E'),  # teal, through violet, to coral
    ('sakura', 'Sakura', 340, 0.70, 'E23E7D', '8E44D9', 'C1121F'),
    ('tangerine', 'Tangerine', 34, 0.85, 'F37021', 'E0A800', 'B3122E'),
    ('lagoon', 'Lagoon', 175, 0.50, '00897B', '6A4CE0'),
    ('candy', 'Candy', 300, 0.55, 'D6249F', '3B5BDB'),
    ('desert', 'Desert', 32, 0.50, 'C2502A', '9C4F96'),
    ('prism', 'Prism', 250, 0.30, '7C3AED', 'F97316'),
]

out_dark = [(c, title) + dark(c, hue, sat, a1, a2, *clip) for c, title, hue, sat, a1, a2, *clip in DARK]
out_light = [(c, title) + light(c, hue, sat, a1, a2, *clip) for c, title, hue, sat, a1, a2, *clip in LIGHT]

# ---------------------------------------------------------------- Classic themes
# Flat, one accent, a lightly tinted background: the look of Studio, Midnight and Arctic.
def classic_dark(hue, sat, depth, accent):
    L = depth; t = {}
    t['paper'] = hsl(hue, sat, L); t['surface'] = hsl(hue, sat, L + .04); t['raised'] = hsl(hue, sat * .95, L + .085)
    t['well'] = hsl(hue, sat * .9, L + .1); t['line'] = hsl(hue, sat * .8, L + .14)
    t['ink'] = hsl(hue, min(.25, sat + .05), .94); t['ink2'] = hsl(hue, sat * .6 + .05, .68); t['ink3'] = hsl(hue, sat * .5 + .04, .54)
    t['accent'] = toward(accent, t['surface'], 5.0, True)
    t['accent2'] = t['accentMid'] = t['accent']; t['accentSoft'] = mix(t['surface'], t['accent'], .2)
    t['clip'] = 'FFC23D' if min(apart(t['accent'], 'E5242B'), apart(t['accent'], 'FF4D4D')) < 30 else 'FF4D4D'
    t['onInk'] = t['paper']; t['onAccent'] = max([t['paper'], 'FFFFFF'], key=lambda c: contrast(c, t['accent']))
    t['disc'] = hsl(hue, sat * .9, L + .105); t['discEdge'] = hsl(hue, sat * .7, L + .22)
    t['shadow'] = '000000'; t['knob'] = hsl(hue, .1, .95); t['meter'] = t['ink']
    return t

def classic_light(hue, sat, accent):
    t = {}
    t['paper'] = hsl(hue, sat, .925); t['surface'] = hsl(hue, sat, .97); t['raised'] = 'FFFFFF'
    t['well'] = hsl(hue, sat * .9, .895); t['line'] = hsl(hue, sat * .6, .84)
    t['ink'] = hsl(hue, .3, .13); t['ink2'] = hsl(hue, .16, .37); t['ink3'] = hsl(hue, .1, .5)
    t['accent'] = toward(accent, t['surface'], 4.5, False)
    t['accent2'] = t['accentMid'] = t['accent']; t['accentSoft'] = mix(t['surface'], t['accent'], .14)
    t['clip'] = '9B1D20' if min(apart(t['accent'], 'E5242B'), apart(t['accent'], 'D7263D')) < 30 else 'D7263D'
    t['onInk'] = t['surface']; t['onAccent'] = max(['FFFFFF', t['ink']], key=lambda c: contrast(c, t['accent']))
    t['disc'] = t['surface']; t['discEdge'] = hsl(hue, sat * .5, .78)
    t['shadow'] = t['ink']; t['knob'] = 'FFFFFF'; t['meter'] = t['ink']
    return t

A = dict(orange='FF8A3D', amber='F2A93B', gold='FFC857', yellow='F5D547', lime='B7F34A', green='4ADE80', mint='3DDC97', teal='2DD4BF',
         cyan='4FD1E8', sky='60A5FA', blue='4C8DFF', violet='A78BFA', magenta='E879F9', pink='F472B6', rose='FB7185', red='FF5C5C',
         coral='FF7A6B', copper='E0915F', ice='A5D8FF', sand='E5C07B', silver='D4D8DE')
BG_DARK = dict(graphite=(215, .08, .085), charcoal=(30, .06, .08), slate=(215, .18, .10), navy=(225, .42, .075), pine=(160, .25, .07),
               plum=(300, .18, .08), espresso=(25, .25, .07), onyx=(0, 0, .025), grey=(0, 0, .165), oxblood=(355, .32, .07),
               abyss=(190, .35, .07), olive=(70, .18, .075))
CLASSIC_DARK = [('graphite', x) for x in ('amber', 'cyan', 'lime', 'rose', 'violet', 'blue')] + \
    [('charcoal', x) for x in ('gold', 'teal', 'coral', 'mint')] + [('slate', x) for x in ('sky', 'orange', 'mint', 'pink')] + \
    [('navy', x) for x in ('gold', 'coral', 'ice', 'lime')] + [('pine', x) for x in ('gold', 'mint', 'copper')] + \
    [('plum', x) for x in ('pink', 'gold', 'teal')] + [('espresso', x) for x in ('amber', 'sand', 'teal')] + \
    [('onyx', x) for x in ('red', 'cyan', 'silver', 'magenta')] + [('grey', x) for x in ('yellow', 'blue', 'green')] + \
    [('oxblood', x) for x in ('gold', 'rose')] + [('abyss', x) for x in ('coral', 'amber')] + [('olive', x) for x in ('sand', 'orange')]
AL = dict(blue='2F6BFF', orange='F07020', teal='0E9F8E', red='E0352B', violet='7C4DFF', green='2E9E4F', indigo='4F46E5', coral='F25F5C',
          copper='B4602B', pink='DB2777', plum='8E44AD')
BG_LIGHT = dict(ivory=(42, .55), cloud=(0, 0), frost=(212, .35), sage=(110, .18), blush=(350, .4), lavender=(262, .35), dune=(32, .35),
                spearmint=(155, .3), mist=(205, .5))
CLASSIC_LIGHT = [('ivory', x) for x in ('orange', 'teal', 'red')] + [('cloud', x) for x in ('blue', 'orange', 'green')] + \
    [('frost', x) for x in ('indigo', 'coral')] + [('sage', x) for x in ('green', 'copper')] + [('blush', x) for x in ('plum', 'teal')] + \
    [('lavender', x) for x in ('violet', 'teal')] + [('dune', x) for x in ('blue', 'green')] + [('spearmint', x) for x in ('teal', 'pink')] + \
    [('mist', x) for x in ('blue', 'orange')]

# ---------------------------------------------------------------- Glass themes
# Translucent panels over three soft colour fields. `panel` is the panels' opacity; text is checked
# against the panel over the brightest field, and the top bar's text against the field alone.
BLOB = .85   # opacity at the centre of a colour field
def glass(dark, hue, sat, blobs, accent):
    t = {}
    if dark:
        t['paper'] = hsl(hue, sat, .06); t['surface'] = hsl(hue, sat, .1); t['raised'] = hsl(hue, sat, .16); t['well'] = hsl(hue, sat, .05)
        t['line'] = 'FFFFFF'; t['lineAlpha'] = .16; t['panel'] = .6
        t['ink'] = 'F5F7FA'; t['ink2'] = hsl(hue, .15, .8); t['ink3'] = hsl(hue, .12, .62)
        t['disc'] = hsl(hue, sat, .14); t['discEdge'] = hsl(hue, sat * .5, .42); t['shadow'] = '000000'; t['knob'] = 'F5F7FA'
    else:
        t['paper'] = hsl(hue, sat, .9); t['surface'] = 'FFFFFF'; t['raised'] = 'FFFFFF'; t['well'] = hsl(hue, sat * .6, .82)
        t['line'] = hsl(hue, .3, .2); t['lineAlpha'] = .14; t['panel'] = .55
        t['ink'] = hsl(hue, .35, .11); t['ink2'] = hsl(hue, .2, .3); t['ink3'] = hsl(hue, .12, .45)
        t['disc'] = 'FFFFFF'; t['discEdge'] = hsl(hue, sat * .4, .7); t['shadow'] = t['ink']; t['knob'] = 'FFFFFF'
    t['blobs'] = blobs
    bright = max(blobs, key=lum) if dark else min(blobs, key=lum)
    field = mix(t['paper'], bright, BLOB)
    t['field'] = field; t['onPanel'] = mix(field, t['surface'], t['panel'])
    t['accent'] = toward(accent, t['onPanel'], 4.5 if dark else 4.0, dark)
    t['accent2'] = t['accentMid'] = t['accent']; t['accentSoft'] = mix(t['surface'], t['accent'], .25)
    t['clip'] = 'FF4D4D' if dark else 'C0281B'
    t['onInk'] = t['paper']; t['onAccent'] = max([t['paper'], 'FFFFFF', t['ink']], key=lambda c: contrast(c, t['accent']))
    t['meter'] = t['ink']
    return t
GLASS = [  # case, title, dark, hue, saturation, colour fields, accent
    ('smokeGlass', 'Smoke Glass', True, 220, .12, ['3A4A6A', '4A3F66', '2E5A5E'], '7DD3FC'),
    ('oceanGlass', 'Ocean Glass', True, 205, .6, ['0B4F78', '0C5E58', '312E81'], '5EEAD4'),
    ('sunsetGlass', 'Sunset Glass', True, 280, .4, ['9A3412', '9D174D', '5B21B6'], 'FDBA74'),
    ('midnightGlass', 'Midnight Glass', True, 235, .5, ['1E3A8A', '581C87', '155E75'], 'A5B4FC'),
    ('emberGlass', 'Ember Glass', True, 10, .3, ['7F1D1D', '9A3412', '713F12'], 'FCD34D'),
    ('frostGlass', 'Frost Glass', False, 210, .35, ['BFDBFE', 'DDD6FE', 'A5F3FC'], '2563EB'),
    ('mintGlass', 'Mint Glass', False, 150, .3, ['A7F3D0', 'BAE6FD', 'D9F99D'], '047857'),
    ('roseGlass', 'Rose Glass', False, 340, .4, ['FBCFE8', 'FED7AA', 'DDD6FE'], 'BE185D'),
]

# ---------------------------------------------------------------- Dual themes
# A calm classic background and two separate colours, without gradients or glow: the first for knobs,
# labels and values, the second for everything switched on (switches, power buttons, the scene) and the meters.
def dual(dark, hue, sat, depth, a1, a2):
    t = classic_dark(hue, sat, depth, a1) if dark else classic_light(hue, sat, a1)
    t['accent2'] = toward(a2, t['surface'], 5.0 if dark else 4.5, dark)
    t['accentMid'] = t['accent']
    reds = ('E5242B', 'FF4D4D', 'D7263D')
    near = lambda c: min(apart(c, r) for r in reds) < 30
    if near(t['accent']) or near(t['accent2']): t['clip'] = 'FFC23D' if dark else '9B1D20'
    t['meter'] = t['accent2'] if not near(t['accent2']) else (t['accent'] if not near(t['accent']) else t['ink'])
    choices = [t['paper'], 'FFFFFF'] if dark else ['FFFFFF', t['ink']]
    t['onAccent'] = max(choices, key=lambda c: min(contrast(c, t['accent']), contrast(c, t['accent2'])))
    return t
DUAL_DARK = [  # title, background hue, saturation, depth, first colour, second colour
    ('Teal & Coral', 215, .08, .085, '2DD4BF', 'FF7A6B'), ('Amber & Sky', 215, .18, .10, 'F2A93B', '60A5FA'),
    ('Lime & Violet', 260, .06, .05, 'B7F34A', 'A78BFA'), ('Cyan & Pink', 225, .42, .075, '4FD1E8', 'F472B6'),
    ('Gold & Rose', 300, .18, .08, 'FFC857', 'FB7185'), ('Mint & Orange', 30, .06, .08, '3DDC97', 'FF8A3D'),
    ('Ice & Gold', 220, .5, .06, 'A5D8FF', 'FFC857'), ('Magenta & Teal', 230, .1, .08, 'E879F9', '2DD4BF'),
    ('Orange & Blue', 0, 0, .15, 'FF9F43', '5B9CFF'), ('Yellow & Purple', 270, .15, .07, 'F5D547', 'C084FC'),
    ('Green & Pink', 160, .25, .07, '4ADE80', 'F472B6'), ('Coral & Mint', 190, .35, .07, 'FF7A6B', '3DDC97'),
    ('Sky & Lime', 0, 0, .03, '60A5FA', 'B7F34A'), ('Lavender & Peach', 250, .2, .09, 'C4B5FD', 'FDBA74'),
    ('Red & Cyan', 215, .08, .06, 'FF5C5C', '4FD1E8'),
]
DUAL_LIGHT = [  # title, background hue, saturation, first colour, second colour
    ('Blue & Orange', 0, 0, '2F6BFF', 'F07020'), ('Teal & Raspberry', 42, .55, '0E9F8E', 'D6336C'),
    ('Violet & Amber', 262, .35, '7C4DFF', 'D98E04'), ('Green & Purple', 110, .18, '2E9E4F', '8E44AD'),
    ('Crimson & Navy', 32, .35, 'D7263D', '1F3A93'), ('Indigo & Coral', 212, .35, '4F46E5', 'F25F5C'),
    ('Emerald & Rose', 155, .3, '059669', 'E11D48'), ('Cobalt & Gold', 45, .4, '1D4ED8', 'C99400'),
    ('Fuchsia & Teal', 350, .4, 'C026D3', '0E9F8E'), ('Orange & Teal', 30, .15, 'F07020', '0E8F9E'),
    ('Plum & Olive', 80, .2, '8E44AD', '6B8E23'), ('Sky & Coral', 205, .5, '0284C7', 'F25F5C'),
    ('Forest & Copper', 110, .18, '2F7D32', 'B4602B'), ('Berry & Blue', 290, .3, 'A21CAF', '2563EB'),
    ('Rust & Slate', 32, .35, 'B7472A', '3E5C76'),
]
def duo_case(title): return 'duo' + ''.join(w[0].upper() + w[1:] for w in title.replace('&', ' ').split())
dual_dark_out = [(duo_case(n), n, dual(True, h, s, d, a1, a2)) for n, h, s, d, a1, a2 in DUAL_DARK]
dual_light_out = [(duo_case(n), n, dual(False, h, s, None, a1, a2)) for n, h, s, a1, a2 in DUAL_LIGHT]

def camel(*words): return words[0] + ''.join(w[0].upper() + w[1:] for w in words[1:])
classic_dark_out = [(camel(bg, ac), f'{bg.title()} {ac.title()}', classic_dark(*BG_DARK[bg], A[ac])) for bg, ac in CLASSIC_DARK]
classic_light_out = [(camel(bg, ac), f'{"Spearmint" if bg == "spearmint" else bg.title()} {ac.title()}', classic_light(*BG_LIGHT[bg], AL[ac])) for bg, ac in CLASSIC_LIGHT]
glass_out = [(c, title, glass(dk, h, s, b, a)) for c, title, dk, h, s, b, a in GLASS]

# Display order fixes the numbers: Paper, Classic dark, Classic light, Glass, Vivid dark, Vivid light.
HAND = {'paper': ('Paper', 'paperLight'), 'studio': ('Studio', 'studioDark'), 'session': ('Session', 'sessionDark'),
        'midnight': ('Midnight', 'midnightDark'), 'tube': ('Tube Amber', 'tubeDark'), 'carbon': ('Carbon', 'carbonDark'),
        'ocean': ('Deep Ocean', 'oceanDark'), 'arctic': ('Arctic', 'arcticLight'), 'sand': ('Sandstone', 'sandLight')}
entries = [('paper', 'paper', '.adaptive', None)]
entries += [(c, 'classicDark', '.dark', None) for c in ('studio', 'session', 'midnight', 'tube', 'carbon', 'ocean')]
entries += [(c, 'classicDark', '.dark', (title, t)) for c, title, t in classic_dark_out]
entries += [(c, 'classicLight', '.light', None) for c in ('arctic', 'sand')]
entries += [(c, 'classicLight', '.light', (title, t)) for c, title, t in classic_light_out]
entries += [(c, 'glass', '.dark' if dk else '.light', (title, t)) for (c, title, t), (_, _, dk, *_) in zip(glass_out, GLASS)]
entries += [(c, 'vividDark', '.dark', (title, t)) for c, title, _, t in out_dark]
entries += [(c, 'vividLight', '.light', (title, t)) for c, title, _, t in out_light]
# Added later, after every earlier number: Dual dark, then Dual light.
entries += [(c, 'dualDark', '.dark', (title, t)) for c, title, t in dual_dark_out]
entries += [(c, 'dualLight', '.light', (title, t)) for c, title, t in dual_light_out]
assert len({e[0] for e in entries}) == len(entries), 'duplicate theme case'

order = ['paper', 'surface', 'raised', 'well', 'line', 'ink', 'ink2', 'ink3', 'accent', 'accent2', 'accentMid', 'accentSoft', 'clip',
         'onInk', 'onAccent', 'disc', 'discEdge', 'shadow', 'knob', 'meter']
def tokens(t):
    args = ', '.join(f'{k}: 0x{t[k]}' for k in order)
    if 'panel' in t: args += f", panel: {t['panel']}, lineAlpha: {t['lineAlpha']}, blobs: [{', '.join('0x' + b for b in t['blobs'])}]"
    return f'Tokens({args})'

# The themes that ship, by number. The numbers were fixed when all 134 candidates above existed (2026-12-14);
# the rest stay in the pool so a theme can come back under its own number. Glass themes would need the
# translucent panels again, which the app no longer draws.
KEEP = {1, 2, 3, 5, 6, 7, 8, 9, 41, 48, 51, 52, 55, 56, 60, 61, 67, 78, 84, 85, 86, 93, 94, 98, 101,
        105, 106, 107, 109, 110, 111, 112, 113, 114, 116, 117, 119, 120, 127, 128, 129}
# Groups in Settings and the menu: classic and dual themes share Dark and Light, the dual ones after the classic ones.
GROUP = {'paper': ('paper', 'paper'), 'classicDark': ('dark', 'classic'), 'dualDark': ('dark', 'dual'),
         'classicLight': ('light', 'classic'), 'dualLight': ('light', 'dual'),
         'vividDark': ('vividDark', 'vivid'), 'vividLight': ('vividLight', 'vivid'), 'glass': (None, None)}
numbered = [(n, *e) for n, e in enumerate(entries, 1)]
shipped = [x for x in numbered if x[0] in KEEP]
assert all(x[2] != 'glass' for x in shipped), 'glass themes need translucent panels'

# Theme names saved by builds before the numbered themes, and the candidate each one became.
LEGACY = {'crimson': 'cherry', 'dawn': 'peach', 'dracula': 'galaxy', 'everforest': 'jungle', 'everforestLight': 'mintLeaf', 'flexoki': 'desert', 'forest': 'jungle', 'githubDimmed': 'glacier', 'githubLight': 'sky', 'gruvbox': 'ember', 'gruvboxLight': 'tangerine', 'kanagawa': 'peacock', 'latte': 'lilac', 'lavender': 'lilac', 'lightOwl': 'lilac', 'lotus': 'lemon', 'mint': 'mintLeaf', 'mocha': 'galaxy', 'monokai': 'solar', 'nightOwl': 'aurora', 'nord': 'glacier', 'nordLight': 'sky', 'oneDark': 'royal', 'oneLight': 'candy', 'poimandres': 'aurora', 'rosepine': 'sunset', 'slate': 'glacier', 'solarized': 'desert', 'synthwave': 'vaporwave', 'tokyo': 'neon', 'tokyoDay': 'sky', 'tweed': 'desert', 'vesper': 'ember'}
# Hand-made themes that no longer ship, so their colours are no longer in Theme.swift.
RETIRED = {'midnight': {'paper': '0C1120', 'accent': '4FD1E8'}, 'sand': {'paper': 'EFE7DC', 'accent': 'B4462B'}}

def handmade_tokens():
    # Paper and accent of the hand-made themes, read from Theme.swift, for the nearest-theme mapping.
    src = open('macos/Sources/CrankUp/Theme.swift').read(); out = dict(RETIRED)
    for case, (_, const) in HAND.items():
        m = re.search(r'static let ' + const + r' = Tokens\(paper: 0x(\w{6}).*?accent: 0x(\w{6})', src, re.S)
        if m: out[case] = {'paper': m.group(1), 'accent': m.group(2)}
    return out
def colours(case, made, hand): return made[1] if made else hand[case]
def nearest(case, scheme, t, pool):
    # The kept theme of the same light or dark scheme whose background and accent are closest in OKLab.
    def dist(a, b): return sum((x - y) ** 2 for x, y in zip(oklab(a), oklab(b)))
    same = [x for x in pool if x[3] == scheme and x[1] != 'paper'] or pool
    return min(same, key=lambda x: dist(t['paper'], x[4]['paper']) + 2 * dist(t['accent'], x[4]['accent']))[1]

if '--check' in sys.argv:
    for n, c, group, scheme, made in shipped:
        if not made: continue
        title, t = made; surf = t.get('onPanel', t['surface'])
        line = (f"{n:03d} {title:18} {group:12} accent {contrast(t['accent'], surf):4.1f} ink {contrast(t['ink'], surf):4.1f} "
                f"ink2 {contrast(t['ink2'], surf):4.1f} ink3 {contrast(t['ink3'], surf):4.1f} onAccent {contrast(t['onAccent'], t['accent']):4.1f}")
        if group.startswith('dual'): line += f"  accent2 {contrast(t['accent2'], surf):4.1f} onAccent2 {contrast(t['onAccent'], t['accent2']):4.1f}"
        print(line)
elif '--cases' in sys.argv:
    print(', '.join(x[1] for x in shipped))
elif '--rust' in sys.argv:
    # The same table for the Rune app in desktop/: `python3 macos/themes.py --rust > desktop/src/theme_table.rs`.
    src = open('macos/Sources/CrankUp/Theme.swift').read()
    def swift_tokens(const):
        m = re.search(r'static let ' + const + r' = Tokens\((.*?)\)', src, re.S)
        return {k: v for k, v in re.findall(r'(\w+): 0x(\w{6})', m.group(1))}
    def rust_tokens(t): return 'Tokens { ' + ', '.join(f'{snake(k)}: 0x{t[k]}' for k in order) + ' }'
    def snake(k): return re.sub(r'([A-Z])', lambda m: '_' + m.group(1).lower(), k)
    hand = handmade_tokens()
    pool = [(n, c, g, scheme, colours(c, made, hand)) for n, c, g, scheme, made in shipped]
    byCase = {c: (n, c, g, scheme, made) for n, c, g, scheme, made in numbered}
    def resolve(case):
        if any(x[1] == case for x in shipped): return case
        n, c, g, scheme, made = byCase[case]
        return nearest(c, scheme, colours(c, made, hand), pool)
    older = {}
    for raw, target in LEGACY.items():
        if target in byCase and not any(x[1] == raw for x in shipped): older[raw] = resolve(target)
    for n, c, g, scheme, made in numbered:
        if n not in KEEP and c not in older: older[c] = resolve(c)
    out = ['// Generated by macos/themes.py --rust: the number, name, group and colours of every theme that ships.',
           '// Do not edit by hand; change the palettes in the script and run',
           '// `python3 macos/themes.py --rust > desktop/src/theme_table.rs`.', '',
           'use crate::theme::{Group, Scheme, Style, ThemeInfo, Tokens};', '',
           f'pub const PAPER_DARK: Tokens = {rust_tokens(swift_tokens("paperDark"))};', '',
           'pub static THEMES: &[ThemeInfo] = &[']
    for n, c, group, scheme, made in shipped:
        if made: title, t = made
        else: title, t = HAND[c][0], swift_tokens(HAND[c][1])
        g, style = GROUP[group]
        g = {'paper': 'Paper', 'dark': 'Dark', 'light': 'Light', 'vividDark': 'VividDark', 'vividLight': 'VividLight'}[g]
        sch = {'.adaptive': 'Adaptive', '.dark': 'Dark', '.light': 'Light'}[scheme]
        out.append(f'    ThemeInfo {{ raw: "{c}", number: {n}, title: "{title}", group: Group::{g}, style: Style::{style.title()}, scheme: Scheme::{sch},')
        out.append(f'        tokens: {rust_tokens(t)} }},')
    out.append('];')
    out.append('')
    out.append('/// Themes saved by earlier builds that no longer ship, each mapped to the nearest theme that does.')
    out.append('pub static OLDER: &[(&str, &str)] = &[')
    items = [f'("{k}", "{v}")' for k, v in sorted(older.items())]
    for i in range(0, len(items), 6): out.append('    ' + ', '.join(items[i:i + 6]) + ',')
    out.append('];')
    print('\n'.join(out))
else:
    hand = handmade_tokens()
    pool = [(n, c, g, scheme, colours(c, made, hand)) for n, c, g, scheme, made in shipped]
    # Every theme name an earlier build may have saved, mapped to the nearest theme that ships.
    older = {}
    previous = LEGACY
    byCase = {c: (n, c, g, scheme, made) for n, c, g, scheme, made in numbered}
    def resolve(case):
        if any(x[1] == case for x in shipped): return case
        n, c, g, scheme, made = byCase[case]
        return nearest(c, scheme, colours(c, made, hand), pool)
    for raw, target in previous.items():
        if target in byCase and not any(x[1] == raw for x in shipped): older[raw] = resolve(target)
    for n, c, g, scheme, made in numbered:
        if n not in KEEP and c not in older: older[c] = resolve(c)
    out = ['// Generated by macos/themes.py: the number, name, group and colours of every theme. Do not edit by hand;',
           '// change the palettes in the script and run `python3 macos/themes.py > macos/Sources/CrankUp/ThemeTable.swift`.', '',
           'extension Theme {', '    static let table: [Theme: Info] = [']
    for n, c, group, scheme, made in shipped:
        title, ref = (HAND[c][0], f'Theme.{HAND[c][1]}') if not made else (made[0], f'Theme.{c}Tokens')
        g, style = GROUP[group]
        out.append(f'        .{c}: Info(number: {n}, title: "{title}", group: .{g}, style: .{style}, scheme: {scheme}, tokens: {ref}),')
    out.append('    ]')
    out.append('    /// Themes saved by earlier builds that no longer ship, each mapped to the nearest theme that does.')
    items = [f'"{k}": .{v}' for k, v in sorted(older.items())]
    out.append('    static let older: [String: Theme] = [')
    for i in range(0, len(items), 6): out.append('        ' + ', '.join(items[i:i + 6]) + ',')
    out.append('    ]')
    for n, c, group, scheme, made in shipped:
        if made: out.append(f'    static let {c}Tokens = {tokens(made[1])}')
    out.append('}')
    print('\n'.join(out))
