//! CLI ARA 787: demo, simular, grafico, serve, --version.
use std::process::ExitCode;
use ara787::exemplo::simulacao_demo;
use ara787::grafico::grafico_svg;
use ara787::json::{ler_pedido, simulacao_json};
use ara787::nucleo::{relatorio_texto, simular};
use ara787::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");
const AJUDA: &str = "\
ARA 787 · SSE & Streams — boias de eventos descendo o rio
Fluxos text/event-stream com replay por Last-Event-ID, heartbeat e retry,
100% local, sem crates externas.

Uso:
  ara787 demo                    replay determinístico da demonstração
  ara787 simular <arquivo.json>  simula reconexão a partir de um JSON
  ara787 simular <arquivo.json> --json
  ara787 grafico [caminho]       gera o SVG (padrão: assets/grafico.svg)
  ara787 serve [porta]           rio interativo em http://127.0.0.1:7870/
  ara787 --version | --help

Exemplo de JSON: exemplo/eventos.json
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("--help") {
        "demo" => {
            println!("ARA 787 · SSE & Streams — demonstração (2026-12-16)");
            print!("{}", relatorio_texto(&simulacao_demo()));
            ExitCode::SUCCESS
        }
        "simular" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara787 simular <arquivo.json> [--json]");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(caminho) {
                Ok(texto) => {
                    let (eventos, capacidade, ultimo) = ler_pedido(&texto);
                    if eventos.is_empty() {
                        eprintln!("nenhum evento no JSON (esperado {{\"eventos\":[{{\"tipo\":..,\"dados\":..}}]}})");
                        return ExitCode::FAILURE;
                    }
                    let s = simular(&eventos, capacidade, ultimo);
                    if args.iter().any(|a| a == "--json") {
                        println!("{}", simulacao_json(&s));
                    } else {
                        print!("{}", relatorio_texto(&s));
                    }
                    if s.replay.lacuna { ExitCode::FAILURE } else { ExitCode::SUCCESS }
                }
                Err(e) => {
                    eprintln!("não consegui ler {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => { println!("gráfico escrito em {caminho}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("não consegui escrever {caminho}: {e}"); ExitCode::FAILURE }
            }
        }
        "serve" => {
            let porta = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => { eprintln!("não consegui subir na porta {porta}: {e}"); ExitCode::FAILURE }
            }
        }
        "--version" | "-V" => { println!("ara787 {VERSAO}"); ExitCode::SUCCESS }
        "--help" | "-h" | "help" => { println!("{AJUDA}"); ExitCode::SUCCESS }
        outro => { eprintln!("comando desconhecido: {outro}\n\n{AJUDA}"); ExitCode::FAILURE }
    }
}
