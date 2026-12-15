//! Demo determinística e offline: encena o elenco de exemplo em
//! processo (sem abrir porta), mostra a máscara de segredos e o replay.

use crate::gravacao::{self, Registro};
use crate::rotas::{self, Resultado};

pub fn executar() -> String {
    let elenco = rotas::elenco_exemplo();
    let mut s = String::new();
    s.push_str("ARA 463 · Dublê — demo\n");
    s.push_str("Teatro de marionetes de APIs: cada rota, um boneco; nenhuma rede.\n\n");
    s.push_str(&format!("Elenco em cena ({} bonecos):\n", elenco.len()));
    for r in &elenco {
        s.push_str(&format!(
            "  {:<6} {:<22} → {}  {}{}\n",
            r.metodo,
            r.caminho,
            r.status,
            r.nome,
            if r.atraso_ms > 0 {
                format!(" (atraso de {}ms)", r.atraso_ms)
            } else {
                String::new()
            }
        ));
    }
    s.push_str("\nCenas encenadas:\n");
    let cenas = [
        ("GET", "/api/usuarios"),
        ("GET", "/api/usuarios/7"),
        ("POST", "/api/pedidos"),
        ("GET", "/api/relatorio"),
        ("DELETE", "/api/usuarios/7"),
        ("GET", "/api/inexistente"),
        ("POST", "/api/usuarios"),
    ];
    let mut encenadas = 0;
    for (metodo, caminho) in cenas {
        match rotas::responder(&elenco, metodo, caminho) {
            Resultado::Ok(resp) => {
                encenadas += 1;
                s.push_str(&format!(
                    "  {:<6} {:<22} → {}  {}\n",
                    metodo,
                    caminho,
                    resp.status,
                    if resp.corpo.is_empty() { "(sem corpo)" } else { &resp.corpo }
                ));
            }
            Resultado::NaoEncontrada => {
                s.push_str(&format!("  {:<6} {:<22} → 404  nenhum boneco encena\n", metodo, caminho));
            }
            Resultado::MetodoErrado(metodos) => {
                s.push_str(&format!(
                    "  {:<6} {:<22} → 405  figurinos aceitos: {}\n",
                    metodo,
                    caminho,
                    metodos.join(", ")
                ));
            }
        }
    }

    // Gravação: o segredo é mascarado antes de ir para o arquivo.
    let registro = Registro {
        metodo: "GET".into(),
        caminho: "/api/usuarios".into(),
        status: 200,
        cabecalhos: vec![
            ("Content-Type".into(), "application/json".into()),
            ("Authorization".into(), "Bearer segredo-de-verdade".into()),
            ("Set-Cookie".into(), "sessao=abc123".into()),
        ],
        corpo: "{\"usuarios\":[],\"total\":0}".into(),
    };
    let mascarado = registro.mascarado();
    s.push_str("\nGravação (segredos mascarados antes do disco):\n");
    for (k, v) in &mascarado.cabecalhos {
        s.push_str(&format!("  {}: {}\n", k, v));
    }
    let arquivo = std::env::temp_dir().join("ara463-demo-gravacao.json");
    let caminho = arquivo.to_string_lossy().to_string();
    let _ = gravacao::salvar(&caminho, std::slice::from_ref(&registro));
    let relidos = gravacao::carregar(&caminho).unwrap_or_default();
    let replay = gravacao::replay(&relidos, "GET", "/api/usuarios");
    s.push_str(&format!(
        "Replay do arquivo: {} registro(s); GET /api/usuarios → {}\n",
        relidos.len(),
        replay.map(|r| r.status.to_string()).unwrap_or_else(|| "não achou".into())
    ));
    let _ = std::fs::remove_file(&arquivo);

    s.push_str(&format!(
        "\nTotal: {} bonecos, {} cenas encenadas de {}, 1 gravação mascarada, 1 replay.\n",
        elenco.len(),
        encenadas,
        cenas.len()
    ));
    s
}
