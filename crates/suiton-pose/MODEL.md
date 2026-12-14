# Pose model

| Field | Value |
| --- | --- |
| Model | RTMPose-M, 256x192 input, SimCC head, 17 COCO keypoints |
| Upstream | OpenMMLab MMPose, RTMPose (Apache-2.0) |
| Converted file | `rtmpose_m_256x192_no_hs.onnx` from `AXERA-TECH/RTMPose` on Hugging Face |
| Download URL | `https://huggingface.co/AXERA-TECH/RTMPose/resolve/726c3acf17cff3a13958bc30da0aa6bf125312b1/rtmpose_m_256x192_no_hs.onnx` |
| Repository commit | `726c3acf17cff3a13958bc30da0aa6bf125312b1` |
| Local path | `models/rtmpose-m-256x192.onnx` (not committed; `*.onnx` is in `.gitignore`) |
| SHA-256 | `87bd9ae001505183d5489065663728728ed6b0a576a11785dcc4efefbe5d4796` |
| Size | 54,332,145 bytes |
| License | Apache-2.0 (licence field of the Hugging Face model card) |

Fetch and verify with `scripts/fetch-pose-model.sh`.

## Contract

- Input: `float32`, shape `[1, 3, 256, 192]` (NCHW), RGB, normalised with mean `[123.675, 116.28, 103.53]` and std `[58.395, 57.12, 57.375]` on the 0..255 scale.
- Preprocessing: the whole frame is letterboxed into 192x256 after a 1.25x box padding, as in the OpenMMLab and AXERA reference scripts.
- Outputs: `simcc_x` `[1, 17, 384]` and `simcc_y` `[1, 17, 512]`. Each keypoint is the argmax bin divided by the split ratio 2. The score is the smaller of the two maxima.
- The file is top-down: it expects a person crop. This crate uses the whole frame as the crop, so the person should fill most of the frame.

## Why not the other candidates

- MoveNet Lightning, ONNX from `onnx-community/movenet-lightning-web` (Apache-2.0): tract failed to analyse the graph. It has a symbolic batch dimension, and its `If` nodes depend on shapes. Pinning the batch dimension moved the failure to an `If` node.
- MoveNet Lightning, ONNX from PINTO_model_zoo `115_MoveNet` (MIT repo, Apache-2.0 model): the graph loaded, but tract ran out of memory during type analysis (a 1.1 GB allocation failed). It was not run further.
- RTMPose-M is the fallback that the brief allows. It is Apache-2.0 and loads in tract after the batch dimension is pinned.
