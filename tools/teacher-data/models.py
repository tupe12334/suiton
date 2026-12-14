"""License guard for the teacher pipeline.

Only models with an Apache-2.0 or MIT licence may load. Each licence below was
read from the model card or repo LICENSE on 2026-12-14.
"""

ALLOWED_MODELS = {
    # HF card: apache-2.0. Makes the people and suit images.
    "black-forest-labs/FLUX.1-schnell": "Apache-2.0",
    # HF card: apache-2.0. Repo LICENSE: Apache-2.0 (code commit 194a30d).
    "fashn-ai/fashn-vton-1.5": "Apache-2.0",
    # HF card: apache-2.0. Pose and YOLOX detector ONNX weights used inside FASHN.
    "fashn-ai/DWPose": "Apache-2.0",
    # HF card: apache-2.0. Planned for the clothing-agnostic mask hook. Not loaded in the pilot.
    "facebook/sam2.1-hiera-small": "Apache-2.0",
}

# Refused on purpose. FASHN's auto-loaded parser inherits the NVIDIA SegFormer
# non-commercial licence (fashn-human-parser README).
REFUSED_MODELS = {"fashn-ai/fashn-human-parser": "NVIDIA SegFormer (non-commercial)"}


class LicenseError(RuntimeError):
    """A model outside the allow-list was about to load."""


def check_models(model_ids):
    """Return {id: licence} for the ids. Raise LicenseError if any id is not allowed."""
    ids = list(model_ids)
    bad = [m for m in ids if m not in ALLOWED_MODELS]
    if bad:
        raise LicenseError(f"Refusing models outside the Apache-2.0/MIT allow-list: {bad}")
    return {m: ALLOWED_MODELS[m] for m in ids}
