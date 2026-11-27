//! Writes the GFX10 code of every shader container in a file (a DLL, a pack) as SP3 text,
//! one file per container named by the hash the layer's logs use (BLAKE3, 16 hex digits).
//!
//!   cargo run --release --example disasm -- <file> <out folder>
use victory_shader::{Container, FourCC};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&args[1]).expect("input");
    let out = std::path::Path::new(&args[2]);
    std::fs::create_dir_all(out).expect("out");
    let mut at = 0;
    let mut n = 0;
    while let Some(i) = bytes[at..].windows(4).position(|w| w == b"DXBC") {
        let start = at + i;
        at = start + 4;
        let Some(size) = bytes.get(start + 24..start + 28).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize) else { break };
        if size < 32 || start + size > bytes.len() {
            continue;
        }
        let c = &bytes[start..start + size];
        let Ok(container) = Container::parse(c) else { continue };
        let hash = blake3::hash(c).to_hex()[..16].to_owned();
        let mut text = String::new();
        for fourcc in [FourCC::DXIL] {
            let Some(part) = container.part(fourcc) else { continue };
            let Ok(programs) = victory_shader::native_programs(part.data) else { continue };
            for (k, p) in programs.iter().enumerate() {
                text += &format!("; program {k} stage {:?} wave64 {} vgprs {} used {:?}\n", p.stage, p.wave64, p.vgprs, p.used);
                match victory_shader::gfx10::decode(&p.code) {
                    Ok(insts) => {
                        for inst in insts {
                            text += &format!("{:5x}: {}\n", inst.offset, inst.text(p.wave64));
                        }
                    }
                    Err(e) => text += &format!("; decode error {e:?}\n"),
                }
            }
        }
        // Strings in the container (entry names, source paths).
        let mut run = Vec::new();
        let mut names = Vec::new();
        for &b in c {
            if b.is_ascii_graphic() { run.push(b) } else { if run.len() >= 6 { names.push(String::from_utf8_lossy(&run).into_owned()) } run.clear() }
        }
        text = format!("; strings {:?}\n", names.iter().filter(|s| s.contains("Output") || s.contains(".hlsl") || s.contains("main")).take(8).collect::<Vec<_>>()) + &text;
        std::fs::write(out.join(format!("{hash}.txt")), text).expect("write");
        n += 1;
        at = start + size;
    }
    println!("{n} containers");
}
