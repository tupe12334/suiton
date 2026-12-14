"""Suit design sampler for the teacher pilot.

Fields and rules mirror crates/suiton-design on branch feat/design-mesh (PR #2):
src/lib.rs defines the fields, src/validate.rs defines the rules. Keep RANGES and
validate() in sync with validate.rs when the Rust side changes.
"""

import math
import random

# field: (min, max), from validate.rs check()
RANGES = {
    "height": (140.0, 210.0),
    "chest": (70.0, 160.0),
    "waist": (50.0, 150.0),
    "hips": (70.0, 170.0),
    "shoulderWidth": (30.0, 60.0),
    "neck": (30.0, 50.0),
    "armLength": (45.0, 80.0),
    "jacketLength": (55.0, 95.0),
    "inseam": (60.0, 100.0),
    "thigh": (40.0, 90.0),
    "lapelWidthCm": (4.0, 12.0),
    "legOpeningCm": (14.0, 35.0),
    "patternScaleCm": (0.5, 50.0),
    "sheen": (0.0, 1.0),
}
BREASTED = ("single", "double")
LAPELS = ("notch", "peak", "shawl")
POCKETS = ("flap", "jetted", "patch")
VENTS = ("none", "center", "side")
FITS = ("slim", "regular", "classic")
SHOULDERS = ("natural", "structured", "roped")
RISES = ("low", "mid", "high")
PLEATS = ("none", "single", "double")
PATTERNS = ("plain", "pinstripe", "chalkstripe", "glencheck", "windowpane", "herringbone", "houndstooth")


def _floor1(x):
    """Round down to one decimal, so rounding never breaks a rule the raw value kept."""
    return math.floor(x * 10) / 10


def validate(d):
    """Return the broken rules as strings. An empty list means valid, as in validate.rs."""
    m, j, t, c = d["measurements"], d["jacket"], d["trousers"], d["cloth"]
    values = {**m, "lapelWidthCm": j["lapelWidthCm"], "legOpeningCm": t["legOpeningCm"],
              "patternScaleCm": c["patternScaleCm"], "sheen": c["sheen"]}
    errors = []
    for field, (lo, hi) in RANGES.items():
        if not lo <= values[field] <= hi:
            errors.append(f"{field} must be between {lo} and {hi}, got {values[field]}")
    if m["waist"] > m["chest"] + 30:
        errors.append("waist must not exceed chest plus 30 cm")
    if m["hips"] > m["chest"] + 40:
        errors.append("hips must not exceed chest plus 40 cm")
    if j["breasted"] == "single":
        buttons_ok = j["buttons"] in (1, 2, 3)
    else:
        buttons_ok = j["buttons"] in (2, 4, 6)
    if not buttons_ok:
        errors.append("button count does not suit the breasting")
    if j["lapel"] == "shawl" and not (j["breasted"] == "single" and j["buttons"] in (1, 2)):
        errors.append("shawl lapels need a single-breasted jacket with 1 or 2 buttons")
    return errors


def sample_design(seed, i):
    """Deterministic: the same (seed, i) always gives the same design."""
    rng = random.Random(f"design:{seed}:{i}")

    def draw(key):
        return _floor1(rng.uniform(*RANGES[key]))

    chest = draw("chest")
    waist = _floor1(rng.uniform(RANGES["waist"][0], min(RANGES["waist"][1], chest + 30)))
    hips = _floor1(rng.uniform(RANGES["hips"][0], min(RANGES["hips"][1], chest + 40)))
    measurements = {
        "height": draw("height"), "chest": chest, "waist": waist, "hips": hips,
        "shoulderWidth": draw("shoulderWidth"), "neck": draw("neck"), "armLength": draw("armLength"),
        "jacketLength": draw("jacketLength"), "inseam": draw("inseam"), "thigh": draw("thigh"),
    }
    breasted = rng.choice(BREASTED)
    buttons = rng.choice((1, 2, 3) if breasted == "single" else (2, 4, 6))
    lapels = ["notch", "peak"]
    if breasted == "single" and buttons <= 2:
        lapels.append("shawl")
    jacket = {
        "breasted": breasted, "buttons": buttons, "lapel": rng.choice(lapels),
        "lapelWidthCm": draw("lapelWidthCm"), "pockets": rng.choice(POCKETS),
        "ticketPocket": rng.random() < 0.5, "vents": rng.choice(VENTS),
        "fit": rng.choice(FITS), "shoulder": rng.choice(SHOULDERS),
    }
    trousers = {
        "rise": rng.choice(RISES), "pleats": rng.choice(PLEATS),
        "cuffs": rng.random() < 0.5, "legOpeningCm": draw("legOpeningCm"),
    }
    cloth = {
        "color": [rng.randrange(20, 201) for _ in range(3)],  # dark to mid tones
        "pattern": rng.choice(PATTERNS),
        "patternColor": [rng.randrange(20, 256) for _ in range(3)],
        "patternScaleCm": draw("patternScaleCm"),
        "sheen": _floor1(rng.random()),
    }
    design = {"measurements": measurements, "jacket": jacket, "trousers": trousers, "cloth": cloth}
    errors = validate(design)
    if errors:
        raise ValueError(errors)  # the sampler must never emit an invalid design
    return design


def _hex(rgb):
    return "#%02X%02X%02X" % tuple(rgb)


def design_prompt(d):
    """FLUX prompt for a ghost-mannequin suit photo on a plain background."""
    j, t, c = d["jacket"], d["trousers"], d["cloth"]
    if c["pattern"] == "plain":
        cloth = f"plain {_hex(c['color'])} suit fabric"
    else:
        cloth = (f"{_hex(c['color'])} suit fabric with {c['pattern']} pattern in {_hex(c['patternColor'])}, "
                 f"{c['patternScaleCm']} cm repeat")
    sheen = "matte" if c["sheen"] < 0.4 else "subtle sheen"
    cuffs = "cuffs" if t["cuffs"] else "no cuffs"
    return (f"ghost mannequin studio photo of a men's two-piece suit on a plain light grey background, "
            f"{j['buttons']}-button {j['breasted']}-breasted jacket, {j['lapel']} lapel, {j['pockets']} pockets, "
            f"vent: {j['vents']}, {j['fit']} fit, {cloth}, {sheen}, "
            f"trousers with {t['pleats']} pleats and {cuffs}, soft studio light, sharp focus")
