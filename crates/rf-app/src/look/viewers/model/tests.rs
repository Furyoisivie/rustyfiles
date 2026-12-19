use std::sync::atomic::AtomicBool;

use super::mesh::Mesh;
use super::raster::{Camera, draw};
use super::short;

fn binary(header: &[u8], triangles: &[[[f32; 3]; 3]]) -> Vec<u8> {
    let mut d = header.to_vec();
    d.resize(80, 0);
    d.extend((triangles.len() as u32).to_le_bytes());
    for t in triangles {
        d.extend([0; 12]);
        t.iter().flatten().for_each(|v| d.extend(v.to_le_bytes()));
        d.extend([0; 2]);
    }
    d
}

fn front() -> Camera {
    Camera { yaw: 0.0, pitch: 0.0, ..Default::default() }
}

#[test]
fn the_three_ways_to_write_a_part_give_the_same_one() {
    let t = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 0.0, 2.0]];
    // binary although it begins with "solid", and with bytes after the last facet
    let mut data = binary(b"solid part", &[t]);
    data.extend(b"made by a CAD program");
    let bin = Mesh::read("stl", data).unwrap();
    let text = b"solid a\r\n facet normal 0 1 0\r\n outer loop\r\n vertex 0 0 0\r\n VERTEX 4e0 0 0\r\n vertex 0 0 +2.0\r\n endloop\r\n endfacet\r\nendsolid a\r\n";
    let text = Mesh::read("stl", text.to_vec()).unwrap();
    // (Y up in OBJ: the same part is written with Y and Z changed over)
    let obj = Mesh::read("obj", b"v 0 0 0\nv 4 0 0\nv 0 2 0\nf 1 2 3".to_vec()).unwrap();
    assert_eq!(bin.triangles, text.triangles);
    assert_eq!(bin.triangles, obj.triangles);
    assert_eq!((bin.size, obj.size), ([4.0, 0.0, 2.0], [4.0, 2.0, 0.0]));
    assert!(bin.triangles.iter().flatten().all(|p| p.iter().map(|v| v * v).sum::<f32>() < 1.0001));
}

#[test]
fn obj_faces_may_count_backwards_and_go_on_in_the_next_line() {
    // (long enough to be read in several pieces: each has to know the corners before it)
    let mut forwards = String::from("# comment\no part\n");
    let mut backwards = forwards.clone();
    for i in 0..500 {
        let corners = format!("v {i} 0 0\nv {i} 1 0\nv {i}.5 1 0\nv {i}.5 0 0 # last\nvt 0 0\n");
        let n = i * 4;
        forwards += &format!("{corners}f {}/1/1 {}/1/1 {}/1/1 {}/1/1\n", n + 1, n + 2, n + 3, n + 4);
        backwards += &format!("{corners}f -4//1 -3//1 \\\r\n -2//1 -1//1 # quad\n");
    }
    let (a, b) = (Mesh::read("obj", forwards.into()).unwrap(), Mesh::read("obj", backwards.into()).unwrap());
    assert_eq!(a.triangles.len(), 1000);
    assert_eq!(a.triangles, b.triangles);
}

#[test]
fn damaged_files_are_refused_and_a_damaged_triangle_is_left_out() {
    for (ext, data) in [
        ("obj", &b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 4"[..]),
        ("obj", b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 -9"),
        ("obj", b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2"),
        ("obj", b"v 0 0\nf 1 1 1"),
        ("obj", b"v 1 1 1\nf 1 1 1"),
        ("obj", b"text of another kind"),
        ("stl", b""),
        ("stl", b"solid a\nvertex 1 2\nendsolid"),
        ("stl", &[0xFF; 200]),
    ] {
        assert!(Mesh::read(ext, data.to_vec()).is_err(), "{ext} {:?}", String::from_utf8_lossy(data));
    }
    let good = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let bad = [[f32::NAN, 0.0, 0.0], [1.0, 0.0, f32::INFINITY], [0.0, 1.0, 0.0]];
    assert_eq!(Mesh::read("stl", binary(b"", &[good, bad])).unwrap().triangles.len(), 1);
}

#[test]
fn thin_triangles_leave_no_holes_and_the_nearest_face_is_seen() {
    // a square cut into 300 strips thinner than a pixel, as CAD programs cut a face, with a smaller square tilted in front of it
    let mut text = String::new();
    for i in 0..=300 {
        text += &format!("v {} -1 0\nv {} 1 0\n", i as f32 / 150.0 - 1.0, i as f32 / 150.0 - 1.0);
    }
    for i in 0..300 {
        let n = i * 2;
        text += &format!("f {} {} {} {}\n", n + 1, n + 3, n + 4, n + 2);
    }
    let alone = Mesh::read("obj", text.clone().into()).unwrap();
    let side = 201;
    let picture = |m: &Mesh| draw(m, front(), (side, side), &AtomicBool::new(false)).unwrap();
    let plain = picture(&alone);
    // the half of the square's side in pixels: its corners are at a distance of 1
    let half = (side as f32 * 0.47 / 2f32.sqrt()) as usize - 1;
    let middle = side / 2;
    for y in middle - half..=middle + half {
        for x in middle - half..=middle + half {
            assert_eq!(plain[(y * side + x) * 4 + 3], 255, "a hole at {x},{y}");
        }
    }
    assert_eq!(plain[3], 0, "nothing beside the part");
    text += "v -0.3 -0.3 0.2\nv 0.3 -0.3 0.2\nv 0 0.3 0.6\nf 603 604 605\n";
    let both = picture(&Mesh::read("obj", text.into()).unwrap());
    let at = |p: &[u8], x: usize, y: usize| p[(y * side + x) * 4..][..4].to_vec();
    assert_ne!(at(&both, middle, middle), at(&plain, middle, middle), "the face in front is seen");
    assert_eq!(at(&both, middle - half / 2, middle), at(&plain, middle, middle), "the square beside it");
}

#[test]
fn a_closed_preview_stops_drawing() {
    let m = Mesh::read("obj", b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3".to_vec()).unwrap();
    assert!(draw(&m, front(), (10, 10), &AtomicBool::new(true)).is_none());
}

#[test]
fn lengths_have_four_digits() {
    assert_eq!([1250.0, 85.363144, 12.5, 0.012345, 0.0].map(short), ["1250", "85.36", "12.5", "0.01235", "0"]);
}

#[test]
fn a_face_seen_from_the_side_leaves_no_stray_pixels() {
    // a closed box turned a full circle: every pixel it covers has a neighbour it covers too
    let text = "v 0 0 0\nv 3 0 0\nv 3 9 0\nv 0 9 0\nv 0 0 2\nv 3 0 2\nv 3 9 2\nv 0 9 2\n\
                f 1 2 3 4\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n";
    let m = Mesh::read("obj", text.into()).unwrap();
    let side = 160;
    for step in 0..200 {
        let camera = Camera { yaw: step as f32 * 0.0314, pitch: 0.3, zoom: 1.7, ..Default::default() };
        let p = draw(&m, camera, (side, side), &AtomicBool::new(false)).unwrap();
        let covered = |x: usize, y: usize| p[(y * side + x) * 4 + 3] != 0;
        for (x, y) in (1..side - 1).flat_map(|y| (1..side - 1).map(move |x| (x, y))) {
            let around = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].iter().filter(|&&(x, y)| covered(x, y)).count();
            assert!(!covered(x, y) || around > 0, "a stray pixel at {x},{y}, step {step}");
            assert!(covered(x, y) || around < 4, "a hole at {x},{y}, step {step}");
        }
    }
}
