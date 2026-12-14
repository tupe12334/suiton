"""Pilot teacher-data generator: FLUX.1-schnell people and suits, FASHN VTON 1.5 targets.

  uv run generate.py --pilot 1000 --out DIR [--weights-dir ./weights] [--seed 0] [--dry-run]

Phase 1 runs FLUX for every sample, then frees it. Phase 2 runs FASHN for every
sample. One model is in VRAM at a time. Rerunning skips finished samples.
"""

import argparse
import gc
import hashlib
import json
import sys
import time
from pathlib import Path

from PIL import Image

import human_parser_stub
from designs import design_prompt, sample_design
from models import check_models
from people import person_spec

# Must run before any fashn_vton import (RealTryOn imports it lazily).
human_parser_stub.install()

W, H = 768, 1024
MODELS_USED = [
    "black-forest-labs/FLUX.1-schnell",
    "fashn-ai/fashn-vton-1.5",
    "fashn-ai/DWPose",
]
REVISIONS = {  # HF repo SHAs read on 2026-12-14
    "black-forest-labs/FLUX.1-schnell": "169573f54945f633efbe126a40a5676b4228363c",
    "fashn-ai/fashn-vton-1.5": "b56146615d758bcdfa0af3083b567c459ac8cde5",
    "fashn-ai/DWPose": "548b5df25b84d9f4aac0611dfa1c2a7a12f15571",
}
FASHN_CODE_COMMIT = "194a30deb69ebf9acc445a13a8695a0d85aa16ea"
TRYON_CATEGORY = "one-pieces"  # the only FASHN category that covers jacket and trousers together


# ---- Model backends. Dry-run uses stubs; real backends import heavy deps lazily. ----

def _solid(text, size=(W, H)):
    digest = hashlib.sha256(text.encode()).digest()
    return Image.new("RGB", size, tuple(digest[:3]))


class DryFlux:
    def __call__(self, prompt, seed):
        return _solid(f"flux:{seed}:{prompt}")


class DryTryOn:
    def __call__(self, person, garment, seed):
        return _solid(f"tryon:{seed}", person.size)


class NoParser:
    """Stands in for FashnHumanParser. FASHN reads its output only when masking is on.
    The pilot runs with masking off (segmentation_free=True, flat-lay garments), so zeros go unused.
    shortcut: parser replaced by zeros, unused while masking is off; upgrade if masking is enabled.
    """

    def predict(self, img_np):
        import numpy as np
        return np.zeros(img_np.shape[:2], dtype=np.uint8)


class RealFlux:
    def __init__(self):
        import torch
        from diffusers import FluxPipeline
        self.torch = torch
        self.pipe = FluxPipeline.from_pretrained(
            "black-forest-labs/FLUX.1-schnell", torch_dtype=torch.bfloat16,
            revision=REVISIONS["black-forest-labs/FLUX.1-schnell"])
        # shortcut: bf16 with CPU offload, not fp8/nf4; upgrade to nf4 if the 24 GB card is too slow.
        self.pipe.enable_model_cpu_offload()

    def __call__(self, prompt, seed):
        gen = self.torch.Generator("cpu").manual_seed(seed)
        return self.pipe(prompt, width=W, height=H, num_inference_steps=4, guidance_scale=0.0,
                         max_sequence_length=256, generator=gen).images[0]


class RealTryOn:
    def __init__(self, weights_dir):
        from fashn_vton import TryOnPipeline

        class PilotTryOn(TryOnPipeline):
            def _setup_hp_model(self):  # never build FashnHumanParser: its weights are non-commercial
                self.hp_model = NoParser()

        self.pipe = PilotTryOn(weights_dir=weights_dir)

    def __call__(self, person, garment, seed):
        out = self.pipe(person_image=person, garment_image=garment, category=TRYON_CATEGORY,
                        garment_photo_type="flat-lay", seed=seed, segmentation_free=True)
        return out.images[0]


def fetch_weights(weights_dir):
    """Download the FASHN weights at the pinned revisions. Same files as FASHN's download_weights.py."""
    from huggingface_hub import hf_hub_download
    root = Path(weights_dir)
    dwpose = root / "dwpose"
    dwpose.mkdir(parents=True, exist_ok=True)
    hf_hub_download("fashn-ai/fashn-vton-1.5", "model.safetensors",
                    revision=REVISIONS["fashn-ai/fashn-vton-1.5"], local_dir=root)
    for name in ("yolox_l.onnx", "dw-ll_ucoco_384.onnx"):
        hf_hub_download("fashn-ai/DWPose", name, revision=REVISIONS["fashn-ai/DWPose"], local_dir=dwpose)


# ---- Hooks for the Rust suiton-pose crate. Pilot returns placeholders. ----

def clothing_agnostic_mask(sample_dir):
    """HOOK: return a PIL 'L' mask for the sample, or None. Pilot: None (all-zero placeholder)."""
    return None


def pose_keypoints(sample_dir):
    """HOOK: return 17 COCO keypoints as [x, y, visibility]. Pilot: placeholder zeros."""
    return [[0.0, 0.0, 0] for _ in range(17)]


# ---- Pipeline ----

def plan_sample(seed, i):
    design = sample_design(seed, i)
    base = seed * 1_000_003 + 3 * i
    return {
        "id": f"{i:05d}",
        "design": design,
        "design_prompt": design_prompt(design),
        "person": person_spec(seed, i),
        "seeds": {"person": base, "suit": base + 1, "tryon": base + 2},
    }


def _load_meta(d):
    path = d / "meta.json"
    return json.loads(path.read_text()) if path.exists() else None


def _save_meta(d, meta):
    (d / "meta.json").write_text(json.dumps(meta, indent=2))


def _build_meta(p, dry_run):
    versions = {m: "stub" if dry_run else f"{m}@{REVISIONS[m]}" for m in MODELS_USED}
    versions["fashn-vton-code"] = "stub" if dry_run else FASHN_CODE_COMMIT
    return {
        "id": p["id"], "dry_run": dry_run, "status": "partial",
        "design": p["design"], "design_prompt": p["design_prompt"],
        "person": p["person"], "seeds": p["seeds"],
        "licenses": check_models(MODELS_USED),
        "model_versions": versions,
        "tryon": {"category": TRYON_CATEGORY, "garment_photo_type": "flat-lay", "segmentation_free": True},
        "placeholders": ["mask", "keypoints"], "seconds": {},
    }


def _free_gpu():
    gc.collect()
    try:
        import torch
        torch.cuda.empty_cache()
    except ImportError:
        pass


def run(pilot, out, seed, dry_run, weights_dir):
    check_models(MODELS_USED)  # refuse before any model or output exists
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    stats = {"generated": 0, "skipped": 0}
    todo = []
    for i in range(pilot):
        p = plan_sample(seed, i)
        d = out / p["id"]
        meta = _load_meta(d)
        if meta and meta.get("dry_run") != dry_run:
            raise ValueError(f"{d} was made with dry_run={meta.get('dry_run')}; use a new --out")
        if meta and meta.get("status") == "done":
            stats["skipped"] += 1
        else:
            todo.append((p, d))

    # Phase 1: FLUX people and suits.
    if todo:
        flux = DryFlux() if dry_run else RealFlux()
        for p, d in todo:
            d.mkdir(exist_ok=True)
            meta = _load_meta(d) or _build_meta(p, dry_run)
            t0 = time.perf_counter()
            if not (d / "person.png").exists():
                flux(p["person"]["prompt"], p["seeds"]["person"]).save(d / "person.png")
            if not (d / "garment.png").exists():
                flux(p["design_prompt"], p["seeds"]["suit"]).save(d / "garment.png")
            meta["seconds"]["flux"] = round(time.perf_counter() - t0, 3)
            _save_meta(d, meta)
        del flux
        _free_gpu()

    # Phase 2: FASHN VTON 1.5 try-on targets.
    if todo:
        if dry_run:
            tryon = DryTryOn()
        else:
            fetch_weights(weights_dir)
            tryon = RealTryOn(weights_dir)
        for p, d in todo:
            meta = _load_meta(d)
            t0 = time.perf_counter()
            if not (d / "target.png").exists():
                person = Image.open(d / "person.png").convert("RGB")
                garment = Image.open(d / "garment.png").convert("RGB")
                tryon(person, garment, p["seeds"]["tryon"]).save(d / "target.png")
            mask = clothing_agnostic_mask(d)
            (mask or Image.new("L", (W, H), 0)).save(d / "mask.png")
            meta["seconds"]["tryon"] = round(time.perf_counter() - t0, 3)
            meta["keypoints"] = pose_keypoints(d)
            meta["status"] = "done"
            _save_meta(d, meta)
            print(f"{p['id']} flux {meta['seconds']['flux']:.2f}s tryon {meta['seconds']['tryon']:.2f}s", flush=True)
            stats["generated"] += 1

    # Manifest is rebuilt from finished samples, so resumes never duplicate lines.
    lines = []
    for d in sorted(x for x in out.iterdir() if x.is_dir()):
        meta = _load_meta(d)
        if meta and meta.get("status") == "done":
            lines.append(json.dumps({"id": meta["id"], "dir": d.name, "dry_run": meta["dry_run"],
                                     "seconds": meta["seconds"]}))
    (out / "manifest.jsonl").write_text("\n".join(lines) + ("\n" if lines else ""))
    return stats


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pilot", type=int, default=1000, help="number of samples")
    ap.add_argument("--out", required=True, help="output directory")
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--weights-dir", default="./weights", help="FASHN weights (model.safetensors, dwpose/)")
    ap.add_argument("--dry-run", action="store_true", help="stub every model; runs on CPU in seconds")
    args = ap.parse_args(argv)
    stats = run(args.pilot, args.out, args.seed, args.dry_run, args.weights_dir)
    print(json.dumps(stats))
    return 0


if __name__ == "__main__":
    sys.exit(main())
