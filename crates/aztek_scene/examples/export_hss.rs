//! Export a scene as a Harold scene file: `export_hss scene.ma scene.hss [width height]`.

use aztek_scene::{ma_file, Session};

/// The command logs its warnings; print them as it makes them.
struct Log;

impl log::Log for Log {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Warn
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("{}", r.args());
        }
    }
    fn flush(&self) {}
}

static LOG: Log = Log;

fn fail(message: String) -> ! {
    eprintln!("export_hss: {message}");
    std::process::exit(1);
}

fn usage() -> ! {
    eprintln!("usage: export_hss <scene.ma> <scene.hss> [width height]");
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(scene), Some(out)) = (args.get(1), args.get(2)) else { usage() };
    let size = match (args.get(3), args.get(4)) {
        (None, None) => None,
        (Some(w), Some(h)) => match (w.parse::<u32>(), h.parse::<u32>()) {
            (Ok(w), Ok(h)) => Some((w, h)),
            _ => fail("width and height must be whole numbers".into()),
        },
        _ => usage(),
    };
    let mut s = Session::new();
    let warnings = ma_file::open_scene(&mut s, scene).unwrap_or_else(|e| fail(e));
    for w in &warnings {
        eprintln!("warning: {w}");
    }
    let _ = log::set_logger(&LOG);
    log::set_max_level(log::LevelFilter::Warn);
    let mut call = serde_json::json!({"filename": out});
    if let Some((w, h)) = size {
        call["width"] = w.into();
        call["height"] = h.into();
    }
    let written = s.run("haroldExportHss", call).unwrap_or_else(|e| fail(format!("haroldExportHss: {e}")));
    for path in written.as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
        println!("{path}");
    }
}
