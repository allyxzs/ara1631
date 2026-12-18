use ara1631::grafico::chart_svg;
use ara1631::nucleo::{analyze, demo_text, to_json, VERB};
use ara1631::web::serve;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() { lang = args[i + 1].clone(); i += 2; }
        else { rest.push(args[i].clone()); i += 1; }
    }
    let cmd = rest.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "version" => println!("ara1631 1.0.0"),
        "demo" => print!("{}", demo_text(&lang)),
        c if c == VERB || c == "analyze" => {
            let Some(path) = rest.get(1) else { eprintln!("missing file"); exit(2); };
            match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| analyze(&t)) {
                Ok(res) => println!("{}", to_json(&res)),
                Err(e) => { eprintln!("{}", e); exit(1); }
            }
        }
        "grafico" => {
            let svg = chart_svg();
            match rest.get(1) {
                Some(p) if p != "-" => { if let Err(e) = std::fs::write(p, svg) { eprintln!("{}", e); exit(1); } }
                _ => print!("{}", svg),
            }
        }
        "serve" => { if let Err(e) = serve() { eprintln!("{}", e); exit(1); } }
        "" => println!("Usage: ara1631 [demo|assess <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]"),
        _ => { println!("Usage: ara1631 [demo|assess <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]"); exit(2); }
    }
}
