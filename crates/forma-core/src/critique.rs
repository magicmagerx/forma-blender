//! Cheap geometric sanity checks an agent can run instead of a render:
//! loose pieces, floating geometry, extreme proportions, odd scale.

use crate::mesh::PolyMesh;

/// Number of face-connected pieces and their face counts (largest first).
pub fn components(mesh: &PolyMesh) -> Vec<usize> {
    let n = mesh.verts.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for f in &mesh.faces {
        let first = f.verts[0];
        for &v in &f.verts[1..] {
            let (a, b) = (find(&mut parent, first), find(&mut parent, v));
            parent[a] = b;
        }
    }
    let mut counts = std::collections::HashMap::new();
    for f in &mesh.faces {
        *counts.entry(find(&mut parent, f.verts[0])).or_insert(0usize) += 1;
    }
    let mut c: Vec<usize> = counts.into_values().collect();
    c.sort_unstable_by(|a, b| b.cmp(a));
    c
}

pub fn critique(mesh: &PolyMesh) -> Vec<String> {
    let mut out = Vec::new();
    if mesh.faces.is_empty() {
        return vec!["EMPTY: part has no faces (a cut/intersect removed everything?)".into()];
    }
    let comp = components(mesh);
    if comp.len() > 1 {
        out.push(format!(
            "LOOSE: {} disconnected pieces (faces {:?}); pieces that should touch must overlap by a few mm so `add` fuses them",
            comp.len(),
            &comp[..comp.len().min(6)]
        ));
    }
    let bb = mesh.aabb();
    let s = bb.size();
    let dims = [s.x, s.y, s.z];
    let (mx, mn) = (dims.iter().cloned().fold(0.0, f64::max), dims.iter().cloned().fold(f64::INFINITY, f64::min));
    if mx > 1000.0 || mx < 1e-3 {
        out.push(format!("SCALE: largest dimension {mx:.4} m; units are meters"));
    }
    if mn > 0.0 && mx / mn > 100.0 {
        out.push(format!("ASPECT: {:.0}:1 slab/needle; check dimensions", mx / mn));
    }
    if bb.min.z > 0.01 * mx.max(1e-9) + 1e-6 {
        out.push(format!("FLOATING: lowest point z={:.3}; use z0=0 or `align_z0(0)` if it should rest on the ground", bb.min.z));
    }
    if out.is_empty() {
        out.push("OK: single piece, grounded, sane proportions".into());
    }
    out
}
