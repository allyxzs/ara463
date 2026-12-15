use ara463_duble::{demo, grafico, gravacao, json, rotas, servidor};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 463 · Dublê — servidor mock local de APIs (teatro de marionetes)

Uso:
  ara463 demo                          demo determinística, offline
  ara463 serve [opções]                sobe o teatro em 127.0.0.1:4630
  ara463 grafico [arquivo]             regrava assets/grafico.svg
  ara463 ajuda                         esta ajuda

Opções do serve:
  --porta N            porta local (padrão 4630, sempre 127.0.0.1)
  --rotas arquivo      elenco inicial em JSON (ver exemplo/rotas.json)
  --gravar URL         modo gravar: proxy para URL http:// indicada
  --replay arquivo     modo replay: responde da gravação, sem rede
  --arquivo arquivo    onde salvar a gravação (padrão gravacao.json)

Sem --rotas, o palco abre com o elenco de exemplo (5 bonecos).
Segredos: Authorization/Cookie/Set-Cookie/X-Api-Key são mascarados
antes de qualquer gravação ir para o disco.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("demo") => {
            print!("{}", demo::executar());
            ExitCode::SUCCESS
        }
        Some("grafico") => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico::gerar()) {
                Ok(()) => {
                    println!("grafico gravado em {}", destino);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", destino, e);
                    ExitCode::FAILURE
                }
            }
        }
        Some("serve") => servir(&args[1..]),
        Some("ajuda") | Some("help") | Some("--help") | Some("-h") | None => {
            print!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        Some(outro) => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::FAILURE
        }
    }
}

fn servir(args: &[String]) -> ExitCode {
    let mut porta: u16 = 4630;
    let mut elenco = rotas::elenco_exemplo();
    let mut estado_modo = servidor::Modo::Mock;
    let mut url_gravar: Option<String> = None;
    let mut arquivo: Option<String> = None;
    let mut gravacoes = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let valor = args.get(i + 1).cloned();
        match args[i].as_str() {
            "--porta" => {
                porta = valor.and_then(|v| v.parse().ok()).unwrap_or(4630);
                i += 2;
            }
            "--rotas" => {
                let Some(arq) = valor else {
                    eprintln!("--rotas precisa de um arquivo");
                    return ExitCode::FAILURE;
                };
                match carregar_rotas(&arq) {
                    Ok(r) => elenco = r,
                    Err(e) => {
                        eprintln!("{}", e);
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--gravar" => {
                let Some(url) = valor else {
                    eprintln!("--gravar precisa de uma URL http://");
                    return ExitCode::FAILURE;
                };
                if !url.starts_with("http://") {
                    eprintln!("a URL de gravação precisa começar com http:// (a std do Rust não tem TLS)");
                    return ExitCode::FAILURE;
                }
                url_gravar = Some(url);
                estado_modo = servidor::Modo::Gravar;
                i += 2;
            }
            "--replay" => {
                let Some(arq) = valor else {
                    eprintln!("--replay precisa de um arquivo de gravação");
                    return ExitCode::FAILURE;
                };
                match gravacao::carregar(&arq) {
                    Ok(regs) => {
                        gravacoes = regs;
                        arquivo = Some(arq);
                        estado_modo = servidor::Modo::Replay;
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--arquivo" => {
                arquivo = valor;
                i += 2;
            }
            outro => {
                eprintln!("opção desconhecida: {}\n\n{}", outro, AJUDA);
                return ExitCode::FAILURE;
            }
        }
    }
    if estado_modo == servidor::Modo::Gravar && arquivo.is_none() {
        arquivo = Some("gravacao.json".to_string());
    }

    let mut estado = servidor::Estado::novo(elenco);
    estado.modo = estado_modo;
    estado.url_gravar = url_gravar;
    estado.arquivo = arquivo;
    estado.gravacoes = gravacoes;
    let modo_nome = estado.modo.nome();
    let n_rotas = estado.rotas.len();
    match servidor::iniciar(porta, estado) {
        Ok((porta_real, _)) => {
            println!(
                "ARA 463 · Dublê em http://127.0.0.1:{}/  (modo {}, {} bonecos) — Ctrl+C encerra a peça",
                porta_real, modo_nome, n_rotas
            );
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
        Err(e) => {
            eprintln!("não consegui escutar em 127.0.0.1:{}: {}", porta, e);
            ExitCode::FAILURE
        }
    }
}

fn carregar_rotas(arq: &str) -> Result<Vec<rotas::Rota>, String> {
    let texto =
        std::fs::read_to_string(arq).map_err(|e| format!("não consegui ler {}: {}", arq, e))?;
    let doc = json::analisar(&texto)?;
    let lista = doc
        .como_lista()
        .or_else(|| doc.get("rotas").and_then(|v| v.como_lista()))
        .ok_or("arquivo de rotas precisa ser uma lista JSON ou {\"rotas\": [...]}")?;
    lista.iter().map(rotas::Rota::de_json).collect()
}
