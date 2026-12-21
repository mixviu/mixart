// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lab renderer for mixart: SVG in, PNG out, fonts only from the files given.
//!
//!   mixart-render IN.svg OUT.png --width W --height H [--font FILE]...
//!
//! No system fonts and no external hrefs, so a render depends only on its
//! inputs and is the same on every machine.
use resvg::{tiny_skia, usvg};

fn main() {
    if let Err(e) = run() {
        eprintln!("mixart-render: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut input, mut output, mut width, mut height, mut fonts) =
        (None, None, 3840u32, 2160u32, Vec::new());
    let mut i = 0;
    while i < args.len() {
        let next = |i: usize| args.get(i + 1).cloned().ok_or(format!("{} needs a value", args[i]));
        match args[i].as_str() {
            "--width" => { width = next(i)?.parse().map_err(|e| format!("--width: {e}"))?; i += 1 }
            "--height" => { height = next(i)?.parse().map_err(|e| format!("--height: {e}"))?; i += 1 }
            "--font" => { fonts.push(next(i)?); i += 1 }
            a if input.is_none() => input = Some(a.to_string()),
            a if output.is_none() => output = Some(a.to_string()),
            a => return Err(format!("unexpected argument {a}")),
        }
        i += 1;
    }
    let input = input.ok_or("usage: mixart-render IN.svg OUT.png --width W --height H [--font FILE]...")?;
    let output = output.ok_or("missing OUT.png")?;

    let mut opt = usvg::Options::default();
    opt.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let db = opt.fontdb_mut();
    for f in &fonts {
        db.load_font_data(std::fs::read(f).map_err(|e| format!("font {f}: {e}"))?);
    }
    for face in db.faces() {
        let names: Vec<&str> = face.families.iter().map(|(n, _)| n.as_str()).collect();
        eprintln!("font: {} weight {}", names.join(", "), face.weight.0);
    }
    let data = std::fs::read(&input).map_err(|e| format!("{input}: {e}"))?;
    let tree = usvg::Tree::from_data(&data, &opt).map_err(|e| format!("{input}: {e}"))?;

    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("bad size")?;
    let size = tree.size();
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / size.width(),
        height as f32 / size.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.save_png(&output).map_err(|e| format!("{output}: {e}"))?;
    println!("{output} {width}x{height}");
    Ok(())
}
