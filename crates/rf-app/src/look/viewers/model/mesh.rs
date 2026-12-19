//! STL and OBJ files read into plain triangles, on every core: a text file of 100 MB is mostly numbers to parse.

use anyhow::{Context, Result, ensure};

pub type Point = [f32; 3];
pub type Triangle = [Point; 3];

/// Enough for a detailed scan; more than this would take the memory of a program, not of a preview.
const MAX_TRIANGLES: usize = 5_000_000;

pub struct Mesh {
    /// Y up, centred on the origin, every corner within 1 of it: the part fits the view however it is turned.
    pub triangles: Vec<Triangle>,
    /// The part's extent along the file's own X, Y and Z. (Neither format says in which unit.)
    pub size: Point,
}

impl Mesh {
    pub fn read(ext: &str, mut data: Vec<u8>) -> Result<Mesh> {
        let mut triangles = if ext == "stl" { stl(&data)? } else { obj(&mut data)? };
        drop(data);
        // a corner that is no number is in no place: its triangle cannot be drawn
        triangles.retain(|t| t.iter().flatten().all(|v| v.abs() < 1e18));
        ensure!(!triangles.is_empty(), "no triangles");
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in triangles.iter().flatten() {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let middle = [0, 1, 2].map(|k| (lo[k] + hi[k]) * 0.5);
        let from_middle = |p: Point| [p[0] - middle[0], p[1] - middle[1], p[2] - middle[2]];
        let radius = triangles.iter().flatten().map(|&p| from_middle(p).iter().map(|v| v * v).sum::<f32>()).fold(0.0, f32::max).sqrt();
        ensure!(radius > 0.0, "no size");
        // CAD programs and 3D printers write STL with Z up, OBJ has Y up
        let z_up = ext == "stl";
        for p in triangles.iter_mut().flatten() {
            let [x, y, z] = from_middle(*p).map(|v| v / radius);
            *p = if z_up { [x, z, -y] } else { [x, y, z] };
        }
        Ok(Mesh { triangles, size: [0, 1, 2].map(|k| hi[k] - lo[k]) })
    }
}

pub fn cores() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get())
}

/// `work` on each part, every part on a thread of its own; the results in the parts' order.
pub fn at_once<T: Send, R: Send>(parts: impl IntoIterator<Item = T>, work: impl Fn(T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|s| {
        let work = &work;
        let threads: Vec<_> = parts.into_iter().map(|p| s.spawn(move || work(p))).collect();
        threads.into_iter().map(|t| t.join().expect("a part of the model")).collect()
    })
}

/// The text in one piece per core, each ending right after an `end`.
fn pieces<'a>(mut data: &'a [u8], end: &[u8]) -> Vec<&'a [u8]> {
    let about = data.len() / cores() + 1;
    let mut out = Vec::new();
    while !data.is_empty() {
        let from = about.min(data.len());
        let cut = data[from..].windows(end.len()).position(|w| w == end).map_or(data.len(), |i| from + i + end.len());
        let (piece, rest) = data.split_at(cut);
        out.push(piece);
        data = rest;
    }
    out
}

fn lines(data: &[u8]) -> impl Iterator<Item = &[u8]> {
    data.split(|b| *b == b'\n')
}

fn words(line: &[u8]) -> impl Iterator<Item = &[u8]> {
    line.split(u8::is_ascii_whitespace).filter(|w| !w.is_empty())
}

fn number<T: std::str::FromStr>(word: Option<&[u8]>) -> Result<T> {
    std::str::from_utf8(word.unwrap_or_default()).ok().and_then(|w| w.parse().ok()).context("a number is missing")
}

fn point<'a>(words: &mut impl Iterator<Item = &'a [u8]>) -> Result<Point> {
    Ok([number(words.next())?, number(words.next())?, number(words.next())?])
}

fn joined<T: Clone>(parts: Vec<Result<Vec<T>>>) -> Result<Vec<T>> {
    Ok(parts.into_iter().collect::<Result<Vec<_>>>()?.concat())
}

fn stl(data: &[u8]) -> Result<Vec<Triangle>> {
    // Binary: 80 bytes of anything, a count, 50 bytes a facet. "solid" at the start proves nothing (some programs write it in binary
    // files too), and bytes may follow the last facet; a text's own letters, read as the count, never fit the file's length.
    let count = data.get(80..84).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if count > 0 && data.len() as u64 >= 84 + count as u64 * 50 {
        ensure!(count <= MAX_TRIANGLES, "{count} triangles");
        let facets = &data[84..84 + count * 50];
        let parts = at_once(facets.chunks((count / cores() + 1) * 50), |part| {
            Ok(part.chunks_exact(50).map(|f| [12, 24, 36].map(|at| [0, 4, 8].map(|k| f32::from_le_bytes([f[at + k], f[at + k + 1], f[at + k + 2], f[at + k + 3]])))).collect())
        });
        return joined(parts);
    }
    let parts = at_once(pieces(data, b"endfacet"), |piece| {
        let mut corners = Vec::new();
        for line in lines(piece) {
            let mut w = words(line);
            if w.next().is_some_and(|w| w.eq_ignore_ascii_case(b"vertex")) {
                corners.push(point(&mut w)?);
            }
        }
        Ok(corners.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect::<Vec<Triangle>>())
    });
    let triangles = joined(parts)?;
    ensure!(triangles.len() <= MAX_TRIANGLES, "{} triangles", triangles.len());
    Ok(triangles)
}

fn obj(data: &mut [u8]) -> Result<Vec<Triangle>> {
    // a long face goes on in the next line after a backslash (Rhino writes them so)
    if data.contains(&b'\\') {
        for at in 0..data.len() {
            let end = at + 1 + usize::from(data.get(at + 1) == Some(&b'\r'));
            if data[at] == b'\\' && data.get(end) == Some(&b'\n') {
                data[at..=end].fill(b' ');
            }
        }
    }
    let pieces = pieces(data, b"\n");
    // A face may count its corners back from the line it is on, so each piece has to know how many corners come before it.
    let mut before = 0;
    let counts = at_once(pieces.iter().copied(), |p| lines(p).filter(|l| words(l).next() == Some(b"v")).count());
    let starts = counts.into_iter().map(|n| (before, before += n).0).collect::<Vec<usize>>();
    let parts = at_once(pieces.into_iter().zip(starts), |(piece, start)| {
        let (mut corners, mut faces) = (Vec::<Point>::new(), Vec::<[usize; 3]>::new());
        for line in lines(piece) {
            let mut w = words(line);
            match w.next() {
                Some(b"v") => corners.push(point(&mut w)?),
                Some(b"f") => {
                    let mut index = || -> Result<Option<usize>> {
                        let Some(word) = w.next().filter(|w| !w.starts_with(b"#")) else { return Ok(None) };
                        let i: i64 = number(word.split(|b| *b == b'/').next())?;
                        let i = if i < 0 { (start + corners.len()) as i64 + i } else { i - 1 };
                        Ok(Some(usize::try_from(i).context("a corner that does not exist")?))
                    };
                    // shortcut: a polygon is drawn as a fan from its first corner, wrong for a hollow outline; cut it into ears if one shows up
                    let (Some(first), Some(mut last)) = (index()?, index()?) else { continue };
                    while let Some(next) = index()? {
                        faces.push([first, last, next]);
                        last = next;
                    }
                }
                _ => {}
            }
        }
        Ok((corners, faces))
    });
    let (corners, faces): (Vec<_>, Vec<_>) = parts.into_iter().collect::<Result<Vec<_>>>()?.into_iter().unzip();
    let (corners, count) = (corners.concat(), faces.iter().map(Vec::len).sum::<usize>());
    ensure!(count <= MAX_TRIANGLES, "{count} triangles");
    let at = |i: usize| corners.get(i).copied().context("a corner that does not exist");
    joined(at_once(faces, |part| part.into_iter().map(|[a, b, c]| Ok([at(a)?, at(b)?, at(c)?])).collect()))
}
