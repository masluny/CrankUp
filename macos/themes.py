# Generates the two-tone theme tokens in Sources/CrankUp/Theme.swift from a background hue and two accents.
#   python3 macos/themes.py           prints the Swift `static let ...Tokens` lines
#   python3 macos/themes.py --check   prints the contrast of every accent and text colour on its surface
import colorsys, sys, math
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
order = ['paper', 'surface', 'raised', 'well', 'line', 'ink', 'ink2', 'ink3', 'accent', 'accent2', 'accentMid', 'accentSoft', 'clip',
         'onInk', 'onAccent', 'disc', 'discEdge', 'shadow', 'knob', 'meter']
if '--check' in sys.argv:
    for c, title, _, t in out_dark + out_light:
        print(f"{title:12} accent {contrast(t['accent'], t['surface']):4.1f} accent2 {contrast(t['accent2'], t['surface']):4.1f} mid {contrast(t['accentMid'], t['surface']):4.1f} "
              f"ink {contrast(t['ink'], t['surface']):4.1f} ink2 {contrast(t['ink2'], t['surface']):4.1f} onAccent {contrast(t['onAccent'], t['accent']):4.1f} "
              f"meter {t['meter']} clip {contrast(t['clip'], t['surface']):4.1f}  {t['accent']} {t['accentMid']} {t['accent2']}")
else:
    for c, title, _, t in out_dark + out_light:
        args = ', '.join(f'{k}: 0x{t[k]}' for k in order)
        print(f'    static let {c}Tokens = Tokens({args})')
