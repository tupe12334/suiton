# Architecture

Suiton redraws every camera frame so you wear the suit you designed. There are no 3D objects.
Everything runs on the phone, in Rust compiled to WebAssembly, with open source code and open weights.

```mermaid
flowchart LR
  D[Suit design<br/>suiton-design] --> G[Suit image]
  C[Camera frame] --> P[Pose + body mask<br/>suiton-pose]
  C --> N[Try-on generator<br/>suiton-gen, burn on WebGPU]
  P --> N
  G --> N
  F[Previous output frame] --> N
  N --> O[Frame with the suit]
  O --> F
```

## Live try-on

- **Generator:** a small one-step mobile U-Net (2–6 M parameters) in [burn](https://burn.dev), running on the phone GPU through WebGPU.
- **Inputs per frame:** the camera frame, a clothing-agnostic body mask, 17 pose heatmaps, the suit image and the previous output frame (for steady video).
- **Output:** the suit pixels plus an alpha mask. Face, hands and background stay exactly as the camera sees them.

## Training (offline, on a GPU machine)

The live model learns from a slow, high-quality teacher. Every model in the chain has an open license, so the trained weights are open too.

| Step | Model | License |
|---|---|---|
| Generate varied people (poses, bodies, skin tones, rooms) | FLUX.1-schnell | Apache-2.0 |
| Generate suit images from designs | FLUX.1-schnell | Apache-2.0 |
| Put each suit on each person (target frames) | FASHN VTON 1.5 | Apache-2.0 |
| Distil into the live generator | suiton-gen (burn) | MIT |

Research try-on datasets such as VITON-HD and Dress Code are for research only, so Suiton does not train on them.
