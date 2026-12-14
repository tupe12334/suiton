import copy
import importlib
import importlib.metadata
import importlib.util
import json
import sys
import tempfile
import types
import unittest
from collections import Counter
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

import designs  # noqa: E402
import generate  # noqa: E402
import models  # noqa: E402
import people  # noqa: E402
from PIL import Image  # noqa: E402


class PipelineTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.out = Path(self.tmp.name) / "pilot"

    def tearDown(self):
        self.tmp.cleanup()

    def test_dry_run_five_samples_writes_every_file_and_manifest(self):
        stats = generate.run(5, self.out, 0, True, "unused")
        self.assertEqual(stats, {"generated": 5, "skipped": 0})
        for i in range(5):
            d = self.out / f"{i:05d}"
            for name in ("person.png", "garment.png", "target.png", "mask.png", "meta.json"):
                self.assertTrue((d / name).exists(), f"{d.name}/{name} missing")
            with Image.open(d / "target.png") as im:
                self.assertEqual(im.size, (768, 1024))
        self.assertEqual(len((self.out / "manifest.jsonl").read_text().splitlines()), 5)
        meta = json.loads((self.out / "00000" / "meta.json").read_text())
        self.assertEqual(meta["status"], "done")
        self.assertIn("flux", meta["seconds"])
        self.assertIn("tryon", meta["seconds"])
        self.assertEqual(meta["licenses"]["black-forest-labs/FLUX.1-schnell"], "Apache-2.0")

    def test_resume_skips_done_and_redoes_lost_sample(self):
        generate.run(5, self.out, 0, True, "unused")
        (self.out / "00002" / "meta.json").unlink()
        stats = generate.run(5, self.out, 0, True, "unused")
        self.assertEqual(stats, {"generated": 1, "skipped": 4})
        self.assertEqual(len((self.out / "manifest.jsonl").read_text().splitlines()), 5)

    def test_dry_run_output_is_not_reused_as_real(self):
        generate.run(1, self.out, 0, True, "unused")
        with self.assertRaises(ValueError):
            generate.run(1, self.out, 0, False, "unused")

    def test_prompts_are_deterministic_per_seed(self):
        def prompts(seed):
            plans = [generate.plan_sample(seed, i) for i in range(20)]
            return [(p["person"]["prompt"], p["design_prompt"]) for p in plans]

        self.assertEqual(prompts(7), prompts(7))
        self.assertNotEqual(prompts(7), prompts(8))

    def test_sampled_designs_pass_tailoring_rules_and_vary(self):
        seen = {k: set() for k in ("breasted", "lapel", "pattern", "vents", "pockets")}
        for i in range(300):
            d = designs.sample_design(1, i)
            self.assertEqual(designs.validate(d), [], i)
            seen["breasted"].add(d["jacket"]["breasted"])
            seen["lapel"].add(d["jacket"]["lapel"])
            seen["pattern"].add(d["cloth"]["pattern"])
            seen["vents"].add(d["jacket"]["vents"])
            seen["pockets"].add(d["jacket"]["pockets"])
        self.assertEqual(seen["breasted"], set(designs.BREASTED))
        self.assertEqual(seen["lapel"], set(designs.LAPELS))
        self.assertEqual(seen["pattern"], set(designs.PATTERNS))
        self.assertEqual(seen["vents"], set(designs.VENTS))
        self.assertEqual(seen["pockets"], set(designs.POCKETS))

    def test_validator_rejects_known_bad_designs(self):
        base = designs.sample_design(1, 0)
        shawl = copy.deepcopy(base)
        shawl["jacket"].update(breasted="single", buttons=3, lapel="shawl")
        self.assertTrue(any("shawl" in e for e in designs.validate(shawl)))
        buttons = copy.deepcopy(base)
        buttons["jacket"].update(breasted="double", buttons=3)
        self.assertTrue(any("button" in e for e in designs.validate(buttons)))
        waist = copy.deepcopy(base)
        waist["measurements"].update(chest=100.0, waist=140.0)
        self.assertTrue(any("waist" in e for e in designs.validate(waist)))
        chest = copy.deepcopy(base)
        chest["measurements"]["chest"] = 60.0
        self.assertTrue(any(e.startswith("chest must be between 70") for e in designs.validate(chest)))

    def test_people_are_balanced_across_axes(self):
        specs = [people.person_spec(0, i) for i in range(70)]
        for axis, values in people.AXES.items():
            counts = Counter(s[axis] for s in specs)
            self.assertEqual(set(counts), set(values), axis)
            self.assertLessEqual(max(counts.values()) - min(counts.values()), 1, axis)

    def test_guard_refuses_non_open_model(self):
        with self.assertRaises(models.LicenseError):
            models.check_models(["fashn-ai/fashn-human-parser"])
        with self.assertRaises(models.LicenseError):
            models.check_models(generate.MODELS_USED + ["some-org/some-model"])

    def test_guard_accepts_allow_listed_models(self):
        licences = models.check_models(generate.MODELS_USED)
        self.assertEqual(set(licences.values()), {"Apache-2.0"})

    def test_run_refuses_before_writing_anything(self):
        with mock.patch.object(generate, "MODELS_USED", ["fashn-ai/fashn-human-parser"]):
            with self.assertRaises(models.LicenseError):
                generate.run(1, self.out, 0, True, "unused")
        self.assertFalse(self.out.exists())

    def test_weights_download_is_pinned_to_revisions(self):
        fake = types.ModuleType("huggingface_hub")
        fake.hf_hub_download = mock.Mock()
        with mock.patch.dict(sys.modules, {"huggingface_hub": fake}):
            generate.fetch_weights(self.out / "weights")
        calls = fake.hf_hub_download.call_args_list
        self.assertEqual(len(calls), 3)
        for call in calls:
            repo = call.args[0]
            self.assertEqual(call.kwargs["revision"], generate.REVISIONS[repo])
        self.assertEqual(calls[0].kwargs["revision"], "b56146615d758bcdfa0af3083b567c459ac8cde5")


class HumanParserStubTests(unittest.TestCase):
    def test_stub_exports_names_fashn_vton_reads(self):
        from fashn_human_parser import (BODY_COVERAGE_TO_LABELS, CATEGORY_TO_BODY_COVERAGE,
                                        FashnHumanParser, IDENTITY_LABELS, LABELS_TO_IDS)
        self.assertEqual(LABELS_TO_IDS["background"], 0)
        self.assertEqual(LABELS_TO_IDS["jewelry"], 17)
        coverage = CATEGORY_TO_BODY_COVERAGE["one-pieces"]
        for label in BODY_COVERAGE_TO_LABELS[coverage] + list(IDENTITY_LABELS):
            self.assertIn(label, LABELS_TO_IDS)

    def test_stub_parser_refuses_to_load(self):
        from fashn_human_parser import FashnHumanParser  # noqa: F401
        with self.assertRaises(RuntimeError):
            FashnHumanParser(device="cpu")

    def test_fashn_human_parser_is_not_an_installed_distribution(self):
        with self.assertRaises(importlib.metadata.PackageNotFoundError):
            importlib.metadata.distribution("fashn-human-parser")

    @unittest.skipUnless(importlib.util.find_spec("torch") and importlib.util.find_spec("cv2"),
                         "needs torch and opencv; runs on the GPU machine")
    def test_fashn_vton_imports_with_stub(self):
        module = importlib.import_module("fashn_vton")
        self.assertTrue(hasattr(module, "TryOnPipeline"))


if __name__ == "__main__":
    unittest.main()
