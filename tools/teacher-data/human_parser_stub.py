"""Stand-in for the fashn-human-parser package. Installed before fashn_vton is imported.

Why: the parser's model is a fine-tuned SegFormer. Its README says it inherits the NVIDIA
SegFormer licence, which is non-commercial. FASHN's pipeline reads these names at import
and at call time, so the stub provides them, and its FashnHumanParser refuses to load.

Label tables copied from fashn-AI/fashn-human-parser src/fashn_human_parser/labels.py
at commit f2771f2fb8655349e87e2869bbde7ace0bd06f2c (read 2026-12-14).
"""

import sys
import types

IDS_TO_LABELS = {
    0: "background", 1: "face", 2: "hair", 3: "top", 4: "dress", 5: "skirt", 6: "pants",
    7: "belt", 8: "bag", 9: "hat", 10: "scarf", 11: "glasses", 12: "arms", 13: "hands",
    14: "legs", 15: "feet", 16: "torso", 17: "jewelry",
}
LABELS_TO_IDS = {v: k for k, v in IDS_TO_LABELS.items()}
CATEGORY_TO_BODY_COVERAGE = {"tops": "upper", "bottoms": "lower", "one-pieces": "full"}
BODY_COVERAGE_TO_LABELS = {
    "upper": ["top", "dress", "scarf"],
    "lower": ["skirt", "pants", "belt"],
    "full": ["top", "dress", "scarf", "skirt", "pants", "belt"],
}
IDENTITY_LABELS = ["face", "hair", "jewelry", "bag", "glasses", "hat"]
EXPORTS = ("IDS_TO_LABELS", "LABELS_TO_IDS", "CATEGORY_TO_BODY_COVERAGE",
           "BODY_COVERAGE_TO_LABELS", "IDENTITY_LABELS", "FashnHumanParser")


class FashnHumanParser:
    def __init__(self, *args, **kwargs):
        raise RuntimeError("human parser stub: the non-commercial parser is never loaded")


def install():
    """Register the stub as sys.modules['fashn_human_parser'], replacing any real copy."""
    module = types.ModuleType("fashn_human_parser")
    for name in EXPORTS:
        setattr(module, name, globals()[name])
    sys.modules["fashn_human_parser"] = module
