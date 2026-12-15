use ara463_duble::gravacao::{self, Registro, MASCARA};
use ara463_duble::json::{analisar, Valor};
use ara463_duble::rotas::{self, Resultado, Rota};
use ara463_duble::{demo, grafico, servidor};
use std::io::{Read, Write};
use std::net::TcpStream;

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

fn status_de(resposta: &str) -> u16 {
    resposta
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap()
}

#[test]
fn roteador_casa_parametro_e_interpola() {
    let elenco = rotas::elenco_exemplo();
    match rotas::responder(&elenco, "GET", "/api/usuarios/7") {
        Resultado::Ok(r) => {
            assert_eq!(r.status, 200);
            assert!(r.corpo.contains("\"id\":\"7\""), "corpo: {}", r.corpo);
        }
        outro => panic!("esperava Ok, veio {:?}", outro),
    }
}

#[test]
fn roteador_404_e_405() {
    let elenco = rotas::elenco_exemplo();
    assert_eq!(rotas::responder(&elenco, "GET", "/nada"), Resultado::NaoEncontrada);
    match rotas::responder(&elenco, "POST", "/api/usuarios") {
        Resultado::MetodoErrado(m) => assert_eq!(m, vec!["GET".to_string()]),
        outro => panic!("esperava MetodoErrado, veio {:?}", outro),
    }
}

#[test]
fn roteador_curinga_e_query() {
    let rota = Rota {
        nome: "Arquivos".into(),
        metodo: "GET".into(),
        caminho: "/arquivos/*".into(),
        status: 200,
        cabecalhos: vec![],
        corpo: "resto={{resto}}".into(),
        atraso_ms: 0,
    };
    match rotas::responder(&[rota], "GET", "/arquivos/a/b.txt?x=1") {
        Resultado::Ok(r) => assert_eq!(r.corpo, "resto=a/b.txt"),
        outro => panic!("esperava Ok, veio {:?}", outro),
    }
}

#[test]
fn rota_invalida_e_recusada() {
    let ruim = analisar("{\"metodo\":\"VOAR\",\"caminho\":\"sem-barra\"}").unwrap();
    assert!(Rota::de_json(&ruim).is_err());
    let status_ruim = analisar("{\"metodo\":\"GET\",\"caminho\":\"/x\",\"status\":999}").unwrap();
    assert!(Rota::de_json(&status_ruim).is_err());
}

#[test]
fn mascara_esconde_segredos() {
    let cabecalhos = vec![
        ("Authorization".to_string(), "Bearer segredo".to_string()),
        ("cookie".to_string(), "sessao=abc".to_string()),
        ("Set-Cookie".to_string(), "sessao=abc".to_string()),
        ("X-Api-Key".to_string(), "chave".to_string()),
        ("Content-Type".to_string(), "application/json".to_string()),
    ];
    let mascarados = gravacao::mascarar(&cabecalhos);
    for (k, v) in &mascarados[..4] {
        assert_eq!(v, MASCARA, "cabeçalho {} não mascarado", k);
    }
    assert_eq!(mascarados[4].1, "application/json");
}

#[test]
fn gravacao_salva_mascarada_e_replay_acha() {
    let registro = Registro {
        metodo: "GET".into(),
        caminho: "/api/usuarios".into(),
        status: 200,
        cabecalhos: vec![("Authorization".into(), "Bearer segredo-de-verdade".into())],
        corpo: "{\"total\":0}".into(),
    };
    let arquivo = std::env::temp_dir().join("ara463-teste-gravacao.json");
    let caminho = arquivo.to_string_lossy().to_string();
    gravacao::salvar(&caminho, std::slice::from_ref(&registro)).unwrap();
    let conteudo = std::fs::read_to_string(&arquivo).unwrap();
    assert!(!conteudo.contains("segredo-de-verdade"), "segredo vazou: {}", conteudo);
    assert!(conteudo.contains(MASCARA));
    let relidos = gravacao::carregar(&caminho).unwrap();
    assert_eq!(relidos.len(), 1);
    assert_eq!(gravacao::replay(&relidos, "GET", "/api/usuarios").unwrap().status, 200);
    assert!(gravacao::replay(&relidos, "POST", "/api/usuarios").is_none());
    let _ = std::fs::remove_file(&arquivo);
}

#[test]
fn json_ida_e_volta() {
    let doc = analisar("{\"a\":[1,2.5,\"três\",true,null],\"b\":{\"c\":\"\\u00e7\"}}").unwrap();
    assert_eq!(doc.get("b").unwrap().get("c").unwrap().como_texto(), Some("ç"));
    let de_novo = analisar(&doc.serializar()).unwrap();
    assert_eq!(doc, de_novo);
    assert!(analisar("{quebrado").is_err());
    assert_eq!(Valor::Num(201.0).serializar(), "201");
}

#[test]
fn api_http_completa() {
    let (porta, _estado) =
        servidor::iniciar(0, servidor::Estado::novo(rotas::elenco_exemplo())).unwrap();

    let palco = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&palco), 200);
    assert!(palco.contains("Dublê"));

    let lista = pedir(porta, "GET /api/rotas HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&lista), 200);
    assert!(lista.contains("/api/usuarios/:id"));

    let mock = pedir(porta, "GET /api/usuarios/42 HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&mock), 200);
    assert!(mock.contains("\"id\":\"42\""));

    let nao_achei = pedir(porta, "GET /api/nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&nao_achei), 404);

    let metodo_errado = pedir(porta, "POST /api/usuarios HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(status_de(&metodo_errado), 405);
    assert!(metodo_errado.contains("Allow: GET"));

    let corpo = "{\"nome\":\"Eco\",\"metodo\":\"GET\",\"caminho\":\"/eco\",\"status\":200,\"corpo\":\"oi\"}";
    let criada = pedir(
        porta,
        &format!(
            "POST /api/rotas HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert_eq!(status_de(&criada), 201);
    let eco = pedir(porta, "GET /eco HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&eco), 200);
    assert!(eco.ends_with("oi"));

    let invalida = pedir(
        porta,
        "POST /api/rotas HTTP/1.1\r\nHost: x\r\nContent-Length: 7\r\n\r\n{quebra",
    );
    assert_eq!(status_de(&invalida), 400);

    let removida = pedir(
        porta,
        "DELETE /api/rotas?metodo=GET&caminho=%2Feco HTTP/1.1\r\nHost: x\r\n\r\n",
    );
    assert_eq!(status_de(&removida), 200);
    let sumiu = pedir(porta, "GET /eco HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&sumiu), 404);

    let cenas = pedir(porta, "GET /api/cenas HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&cenas), 200);
    assert!(cenas.contains("/api/usuarios/42"));
}

#[test]
fn replay_http_sem_rede() {
    let mut estado = servidor::Estado::novo(vec![]);
    estado.modo = servidor::Modo::Replay;
    estado.gravacoes = vec![Registro {
        metodo: "GET".into(),
        caminho: "/gravado".into(),
        status: 200,
        cabecalhos: vec![("Content-Type".into(), "application/json".into())],
        corpo: "{\"da\":\"gravacao\"}".into(),
    }];
    let (porta, _e) = servidor::iniciar(0, estado).unwrap();
    let r = pedir(porta, "GET /gravado HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&r), 200);
    assert!(r.contains("gravacao"));
    let fora = pedir(porta, "GET /outro HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status_de(&fora), 404);
}

#[test]
fn gravar_faz_proxy_e_mascara_no_arquivo() {
    // Origem local de mentira (outro Dublê) — nada de rede externa.
    let (porta_origem, _o) =
        servidor::iniciar(0, servidor::Estado::novo(rotas::elenco_exemplo())).unwrap();
    let arquivo = std::env::temp_dir().join("ara463-teste-proxy.json");
    let caminho = arquivo.to_string_lossy().to_string();
    let mut estado = servidor::Estado::novo(vec![]);
    estado.modo = servidor::Modo::Gravar;
    estado.url_gravar = Some(format!("http://127.0.0.1:{}", porta_origem));
    estado.arquivo = Some(caminho.clone());
    let (porta, _e) = servidor::iniciar(0, estado).unwrap();

    let r = pedir(
        porta,
        "GET /api/usuarios HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer segredo-de-verdade\r\n\r\n",
    );
    assert_eq!(status_de(&r), 200);
    assert!(r.contains("\"total\":2"));
    let conteudo = std::fs::read_to_string(&arquivo).unwrap();
    assert!(!conteudo.contains("segredo-de-verdade"));
    let relidos = gravacao::carregar(&caminho).unwrap();
    assert_eq!(relidos.len(), 1);
    assert_eq!(relidos[0].status, 200);
    let _ = std::fs::remove_file(&arquivo);
}

#[test]
fn demo_e_deterministica_e_tem_ancoras() {
    let a = demo::executar();
    let b = demo::executar();
    assert_eq!(a, b);
    assert!(a.contains("5 bonecos, 5 cenas encenadas de 7"));
    assert!(a.contains("Authorization: ***mascarado***"));
    assert!(!a.contains("segredo-de-verdade"));
}

#[test]
fn grafico_confere_byte_a_byte() {
    let esperado = std::fs::read_to_string("assets/grafico.svg")
        .expect("assets/grafico.svg precisa existir (cargo run -- grafico)");
    assert_eq!(grafico::gerar(), esperado);
}
