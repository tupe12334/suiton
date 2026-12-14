# Teacher data pilot

Offline tooling that makes the training pairs for the Suiton live generator.
It runs only on a GPU machine. The runtime stays in Rust; see `docs/architecture.md`.

For each sample the pipeline writes:

- `person.png`: a varied person (FLUX.1-schnell, 4 steps, 768x1024).
- `garment.png`: a ghost-mannequin photo of a suit from a sampled design (FLUX.1-schnell).
- `target.png`: the suit put on the person (FASHN VTON 1.5, category `one-pieces`, flat-lay garment).
- `mask.png`: clothing-agnostic body mask. Placeholder in the pilot.
- `meta.json`: design, prompts, seeds, licences, model revisions, per-phase seconds, placeholder list.
- `manifest.jsonl` (in the output root): one line per finished sample.

## License chain

| Step | Model (Hugging Face id) | Revision | Licence | Checked on |
|---|---|---|---|---|
| People and suit images | `black-forest-labs/FLUX.1-schnell` | `169573f` | Apache-2.0 | HF model card |
| Try-on target | `fashn-ai/fashn-vton-1.5` (code `194a30d`) | `b561466` | Apache-2.0 | HF model card, repo `LICENSE` |
| Pose and detector (used inside FASHN) | `fashn-ai/DWPose` | `548b5df` | Apache-2.0 | HF model card |
| Clothing-agnostic mask (planned hook) | `facebook/sam2.1-hiera-small` | `ee5bba1` | Apache-2.0 | HF model card. Not loaded in the pilot |

Excluded on purpose: `fashn-ai/fashn-human-parser`. Its README says it inherits the
NVIDIA SegFormer licence, which is non-commercial.

The package is never installed. `pyproject.toml` installs `fashn-vton` at commit `194a30d` with its
other runtime dependencies listed explicitly, and drops `fashn-human-parser` with an
`override-dependencies` marker. `human_parser_stub.py` registers a stub `fashn_human_parser`
module before `fashn_vton` is imported. The stub exports the label tables FASHN reads
(copied from upstream commit `f2771f2`) and a `FashnHumanParser` that refuses to load.
`generate.py` also replaces the parser inside the pipeline with `NoParser`. FASHN reads the parser
output only when masking is on, and the pilot runs with masking off (`segmentation_free=True`,
flat-lay garments).

The FASHN weights download uses revision `b561466` (model) and `548b5df` (DWPose), set in
`fetch_weights()`.

`models.py` holds the allow-list. `generate.py` refuses to start if any model id is not on it.

## How to run

```sh
cd tools/teacher-data
uv run generate.py --pilot 1000 --out /data/suiton-pilot --weights-dir ./weights
```

The FASHN weights are downloaded automatically at the pinned revisions on the first real run.

Dry run (stubs, CPU, seconds):

```sh
uv run generate.py --pilot 5 --out /tmp/suiton-dry --dry-run
```

Tests (stdlib unittest, needs Pillow only):

```sh
python3 -m unittest discover -s tests -v
```

Rerunning the same command skips finished samples. A dry-run output directory cannot be
reused for a real run.

## Expected time (estimate, not measured)

- FASHN VTON 1.5: about 5 s on H100 and 6 s on A100 (published). An RTX 3090 is roughly
  2 to 3 times slower, so about 12 to 18 s.
- FLUX.1-schnell, 4 steps at 768x1024: about 2 to 5 s per image on a 3090, more with CPU offload.
- Per sample: about 20 to 30 s. Pilot of 1,000 samples: about 6 to 8 hours on one RTX 3090.

## VRAM

The two phases never overlap. Phase 1 runs FLUX for all samples. Phase 2 runs FASHN for all samples.

- FLUX.1-schnell: bf16 with CPU offload in the pilot. Full bf16 does not fit 24 GB well.
  fp8 or nf4 is the plan if offload is too slow.
- FASHN VTON 1.5: about 8 GB.

## Disk

About 3.5 MB per sample (three PNGs at 768x1024 plus meta). About 3.5 GB per 1,000 samples.
These are estimates until the first real run.

## Hooks for suiton-pose

`clothing_agnostic_mask()` and `pose_keypoints()` in `generate.py` are the hooks.
The Rust `suiton-pose` CLI fills them later. The pilot writes an all-zero mask and zero keypoints,
and `meta.json` lists both under `placeholders`.

## Not yet confirmed

- The exact package versions in `pyproject.toml` are lower bounds. Run `uv lock` on the GPU machine.
- `RealFlux` and `RealTryOn` have never run. Only the dry-run path is tested.
- `uv lock` has not been run. The `override-dependencies` marker has not been checked with uv.
- `test_fashn_vton_imports_with_stub` is skipped without torch and runs on the GPU machine.
