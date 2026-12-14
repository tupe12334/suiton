"""Balanced FLUX prompts for varied people.

Each axis has its own seeded order. Sample i takes value i mod len(axis) of that
order, so every axis is balanced to within one sample. Axes advance together, so
joint combinations are a mixed-radix sweep, not independent random draws.
"""

import random

AXES = {
    "gender": ("man", "woman"),
    "age": ("aged 20-29", "aged 30-39", "aged 40-49", "aged 50-59", "aged 60-69"),
    "body": ("slim", "average", "athletic", "broad", "plus-size"),
    "skin": ("very fair", "fair", "light olive", "medium brown", "dark brown", "very dark"),
    "pose": ("standing facing the camera, arms relaxed",
             "facing the camera, hands in pockets",
             "facing the camera, one hand raised in a wave"),
    "room": ("modern living room", "office corridor", "kitchen", "bedroom",
             "outdoor cafe terrace", "hallway with a wall mirror"),
    "framing": ("phone selfie framing, waist up", "full body, head to feet"),
    "light": ("soft window light", "warm lamp light", "overcast daylight", "bright studio light"),
}


def person_spec(seed, i):
    """Deterministic: the same (seed, i) always gives the same spec and prompt."""
    spec = {}
    for axis, values in AXES.items():
        order = list(values)
        random.Random(f"people:{seed}:{axis}").shuffle(order)
        spec[axis] = order[i % len(order)]
    spec["prompt"] = (f"photo of a {spec['age']} {spec['gender']}, {spec['body']} build, {spec['skin']} skin, "
                      f"{spec['pose']}, in a {spec['room']}, {spec['framing']}, {spec['light']}, "
                      "wearing a plain fitted white t-shirt and dark trousers, realistic, natural skin texture")
    return spec
