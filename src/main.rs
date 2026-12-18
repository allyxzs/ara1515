
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone()).unwrap_or_else(|| "en".into());
    let cmd = args.first().map(|x| x.as_str()).unwrap_or("demo");
    let disclaimer = match lang.as_str() { "pt" => DISCLAIMER_PT, "es" => DISCLAIMER_ES, _ => DISCLAIMER_EN };
    match cmd {
        "--version" | "-V" | "version" => { println!("ara1515 1.0.0"); ExitCode::SUCCESS }
        "demo" => { println!("{}", ara1515::nucleo::demo().pretty()); println!("\n{}", disclaimer); ExitCode::SUCCESS }
        "plan" => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("usage: ara1515 plan <file.json>"); return ExitCode::FAILURE; } };
            let text = match std::fs::read_to_string(path) { Ok(t) => t, Err(e) => { eprintln!("cannot read {}: {}", path, e); return ExitCode::FAILURE; } };
            match ara1515::json::parse(&text).and_then(|v| ara1515::nucleo::analyze(&v)) {
                Ok(v) => { println!("{}", v.pretty()); println!("\n{}", disclaimer); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let svg = ara1515::nucleo::grafico_svg();
            match args.get(1) { Some(p) => match std::fs::write(p, &svg) { Ok(()) => { println!("wrote {}", p); ExitCode::SUCCESS } Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
                None => { print!("{}", svg); ExitCode::SUCCESS } }
        }
        "serve" => match ara1515::web::serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1515 [demo|plan <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]"); ExitCode::FAILURE }
    }
}
const DISCLAIMER_EN: &str = "Educational planning only — not financial or legal advice and not a negotiation service. Discounts, rates and acceptance depend entirely on each creditor; confirm any agreement in writing, check the total cost and your consumer rights, and seek a qualified professional or consumer-protection body before signing.";
const DISCLAIMER_PT: &str = "Apenas planejamento educacional — não é aconselhamento financeiro nem jurídico e não é um serviço de negociação. Descontos, taxas e aceitação dependem de cada credor; confirme qualquer acordo por escrito, confira o custo total e seus direitos de consumidor e procure um profissional qualificado ou órgão de defesa do consumidor antes de assinar.";
const DISCLAIMER_ES: &str = "Solo planificación educativa: no es asesoramiento financiero ni legal ni un servicio de negociación. Descuentos, tasas y aceptación dependen de cada acreedor; confirma todo acuerdo por escrito, revisa el costo total y tus derechos de consumidor y busca un profesional calificado o un organismo de defensa del consumidor antes de firmar.";
