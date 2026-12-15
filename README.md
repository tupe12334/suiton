# Suiton

Design a suit, then see it live on your body through your phone camera.
Free and 100% open source. The design logic, the suit generator and the pose model run in Rust,
compiled to WebAssembly, in your browser. Nothing leaves your phone.

## How it works

1. **Build** – choose the cut, lapels, buttons, pockets, vents, cloth and your measurements.
2. **Generate** – Rust builds a 3D suit mesh from the design.
3. **Try on** – an open pose model (run in Rust) tracks your body, and the suit follows you live.

## See also

- [moadim](https://moadim.io/) — loop engineering: build, schedule & run agent loops.
