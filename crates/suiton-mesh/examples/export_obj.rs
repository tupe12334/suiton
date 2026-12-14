//! Writes the default suit as a Wavefront OBJ file, one object per part.
//!
//! Usage: `cargo run -p suiton-mesh --example export_obj -- <out.obj>`

use std::fs::File;
use std::io::{BufWriter, Write};

use suiton_design::SuitDesign;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: export_obj <out.obj>")?;
    let mesh = suiton_mesh::generate(&SuitDesign::default());

    let mut out = BufWriter::new(File::create(&path)?);
    let (mut vertices, mut triangles) = (0usize, 0usize);
    for part in &mesh.parts {
        writeln!(out, "o {:?}", part.name)?;
        for p in &part.positions {
            writeln!(out, "v {} {} {}", p[0], p[1], p[2])?;
        }
        for n in &part.normals {
            writeln!(out, "vn {} {} {}", n[0], n[1], n[2])?;
        }
        for uv in &part.uvs {
            writeln!(out, "vt {} {}", uv[0], uv[1])?;
        }
        for t in part.indices.as_chunks::<3>().0 {
            let base = vertices + 1;
            let (a, b, c) = (
                base + t[0] as usize,
                base + t[1] as usize,
                base + t[2] as usize,
            );
            writeln!(out, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}")?;
        }
        vertices += part.positions.len();
        triangles += part.indices.len() / 3;
    }
    out.flush()?;
    println!(
        "{} parts, {vertices} vertices, {triangles} triangles, written to {path}",
        mesh.parts.len()
    );
    Ok(())
}
