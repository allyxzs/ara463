//! O palco em si: servidor HTTP só com a std, escutando em 127.0.0.1.
//!
//! Rotas internas: `GET /` (teatro), `GET|POST|DELETE /api/rotas`,
//! `GET /api/cenas`, `GET /api/estado`, `POST /api/modo`.
//! Qualquer outro caminho é encenado conforme o modo: mock (elenco),
//! gravar (proxy para a URL indicada + arquivo mascarado) ou replay.

use crate::gravacao::{self, Registro};
use crate::json::{analisar, Valor};
use crate::rotas::{self, Resultado, Rota};
use crate::ui;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Modo {
    Mock,
    Gravar,
    Replay,
}

impl Modo {
    pub fn nome(&self) -> &'static str {
        match self {
            Modo::Mock => "mock",
            Modo::Gravar => "gravar",
            Modo::Replay => "replay",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Cena {
    pub metodo: String,
    pub caminho: String,
    pub status: u16,
    pub origem: String,
}

pub struct Estado {
    pub rotas: Vec<Rota>,
    pub cenas: Vec<Cena>,
    pub modo: Modo,
    pub gravacoes: Vec<Registro>,
    pub arquivo: Option<String>,
    pub url_gravar: Option<String>,
}

impl Estado {
    pub fn novo(rotas: Vec<Rota>) -> Estado {
        Estado {
            rotas,
            cenas: Vec::new(),
            modo: Modo::Mock,
            gravacoes: Vec::new(),
            arquivo: None,
            url_gravar: None,
        }
    }
    fn registrar_cena(&mut self, metodo: &str, caminho: &str, status: u16, origem: &str) {
        self.cenas.push(Cena {
            metodo: metodo.to_string(),
            caminho: caminho.to_string(),
            status,
            origem: origem.to_string(),
        });
        if self.cenas.len() > 50 {
            self.cenas.remove(0);
        }
    }
}

pub type Compartilhado = Arc<Mutex<Estado>>;

/// Sobe o servidor numa thread; devolve a porta real (útil com porta 0).
pub fn iniciar(porta: u16, estado: Estado) -> std::io::Result<(u16, Compartilhado)> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    let porta_real = ouvinte.local_addr()?.port();
    let compartilhado: Compartilhado = Arc::new(Mutex::new(estado));
    let copia = Arc::clone(&compartilhado);
    std::thread::spawn(move || {
        for fluxo in ouvinte.incoming() {
            if let Ok(fluxo) = fluxo {
                let est = Arc::clone(&copia);
                std::thread::spawn(move || atender(fluxo, est));
            }
        }
    });
    Ok((porta_real, compartilhado))
}

struct Pedido {
    metodo: String,
    caminho: String,
    cabecalhos: Vec<(String, String)>,
    corpo: Vec<u8>,
}

fn ler_pedido(fluxo: &mut TcpStream) -> Option<Pedido> {
    fluxo.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 4096];
    let fim_cabeca = loop {
        if let Some(pos) = encontrar(&buf, b"\r\n\r\n") {
            break pos + 4;
        }
        match fluxo.read(&mut pedaco) {
            Ok(0) => return None,
            Ok(n) => buf.extend_from_slice(&pedaco[..n]),
            Err(_) => return None,
        }
        if buf.len() > 1_048_576 {
            return None;
        }
    };
    let cabeca = String::from_utf8_lossy(&buf[..fim_cabeca]).to_string();
    let mut linhas = cabeca.lines();
    let primeira = linhas.next()?;
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next()?.to_uppercase();
    let caminho = partes.next()?.to_string();
    let mut cabecalhos = Vec::new();
    let mut tamanho = 0usize;
    for linha in linhas {
        if let Some((k, v)) = linha.split_once(':') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if k.eq_ignore_ascii_case("content-length") {
                tamanho = v.parse().unwrap_or(0);
            }
            cabecalhos.push((k, v));
        }
    }
    let mut corpo = buf[fim_cabeca..].to_vec();
    while corpo.len() < tamanho {
        match fluxo.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => corpo.extend_from_slice(&pedaco[..n]),
            Err(_) => break,
        }
    }
    corpo.truncate(tamanho);
    Some(Pedido { metodo, caminho, cabecalhos, corpo })
}

fn encontrar(buf: &[u8], agulha: &[u8]) -> Option<usize> {
    buf.windows(agulha.len()).position(|j| j == agulha)
}

fn texto_status(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        _ => "Status",
    }
}

fn responder_http(
    fluxo: &mut TcpStream,
    status: u16,
    cabecalhos: &[(String, String)],
    corpo: &str,
) {
    let mut cabeca = format!("HTTP/1.1 {} {}\r\n", status, texto_status(status));
    let tem_tipo = cabecalhos.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-type"));
    for (k, v) in cabecalhos {
        if k.eq_ignore_ascii_case("content-length") || k.eq_ignore_ascii_case("connection") {
            continue;
        }
        cabeca.push_str(&format!("{}: {}\r\n", k, v));
    }
    if !tem_tipo {
        let tipo = if corpo.trim_start().starts_with(['{', '[']) {
            "application/json; charset=utf-8"
        } else {
            "text/plain; charset=utf-8"
        };
        cabeca.push_str(&format!("Content-Type: {}\r\n", tipo));
    }
    cabeca.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    ));
    let _ = fluxo.write_all(cabeca.as_bytes());
    let _ = fluxo.write_all(corpo.as_bytes());
}

fn erro_json(fluxo: &mut TcpStream, status: u16, mensagem: &str) {
    let corpo = Valor::obj(vec![("erro", Valor::texto(mensagem))]).serializar();
    responder_http(fluxo, status, &[], &corpo);
}

fn atender(mut fluxo: TcpStream, estado: Compartilhado) {
    let Some(pedido) = ler_pedido(&mut fluxo) else { return };
    let caminho_limpo = pedido.caminho.split('?').next().unwrap_or("").to_string();
    match caminho_limpo.as_str() {
        "/" => {
            if pedido.metodo != "GET" {
                return erro_json(&mut fluxo, 405, "o palco só aceita GET");
            }
            responder_http(
                &mut fluxo,
                200,
                &[("Content-Type".into(), "text/html; charset=utf-8".into())],
                ui::PAGINA,
            );
        }
        "/api/rotas" => api_rotas(&mut fluxo, &estado, &pedido),
        "/api/cenas" => {
            if pedido.metodo != "GET" {
                return erro_json(&mut fluxo, 405, "/api/cenas só aceita GET");
            }
            let est = estado.lock().unwrap();
            let cenas = Valor::Lista(
                est.cenas
                    .iter()
                    .map(|c| {
                        Valor::obj(vec![
                            ("metodo", Valor::texto(&c.metodo)),
                            ("caminho", Valor::texto(&c.caminho)),
                            ("status", Valor::Num(c.status as f64)),
                            ("origem", Valor::texto(&c.origem)),
                        ])
                    })
                    .collect(),
            );
            let corpo = Valor::obj(vec![("cenas", cenas)]).serializar();
            responder_http(&mut fluxo, 200, &[], &corpo);
        }
        "/api/estado" => {
            if pedido.metodo != "GET" {
                return erro_json(&mut fluxo, 405, "/api/estado só aceita GET");
            }
            let est = estado.lock().unwrap();
            let corpo = Valor::obj(vec![
                ("modo", Valor::texto(est.modo.nome())),
                ("rotas", Valor::Num(est.rotas.len() as f64)),
                ("gravacoes", Valor::Num(est.gravacoes.len() as f64)),
                ("cenas", Valor::Num(est.cenas.len() as f64)),
            ])
            .serializar();
            responder_http(&mut fluxo, 200, &[], &corpo);
        }
        "/api/modo" => api_modo(&mut fluxo, &estado, &pedido),
        _ if caminho_limpo.starts_with("/api/") && eh_interna(&caminho_limpo) => {
            erro_json(&mut fluxo, 404, "bastidor desconhecido");
        }
        _ => encenar(&mut fluxo, &estado, &pedido),
    }
}

fn eh_interna(caminho: &str) -> bool {
    // /api/rotas, /api/cenas, /api/estado e /api/modo são tratados antes;
    // qualquer outro /api/* pode ser rota mock do usuário.
    matches!(caminho, "/api/rotas" | "/api/cenas" | "/api/estado" | "/api/modo")
}

fn api_rotas(fluxo: &mut TcpStream, estado: &Compartilhado, pedido: &Pedido) {
    match pedido.metodo.as_str() {
        "GET" => {
            let est = estado.lock().unwrap();
            let corpo = Valor::obj(vec![(
                "rotas",
                Valor::Lista(est.rotas.iter().map(|r| r.para_json()).collect()),
            )])
            .serializar();
            responder_http(fluxo, 200, &[], &corpo);
        }
        "POST" => {
            let texto = String::from_utf8_lossy(&pedido.corpo);
            let rota = analisar(&texto).and_then(|v| Rota::de_json(&v));
            match rota {
                Ok(rota) => {
                    let corpo = Valor::obj(vec![("rota", rota.para_json())]).serializar();
                    let mut est = estado.lock().unwrap();
                    est.rotas
                        .retain(|r| !(r.metodo == rota.metodo && r.caminho == rota.caminho));
                    est.rotas.push(rota);
                    responder_http(fluxo, 201, &[], &corpo);
                }
                Err(e) => erro_json(fluxo, 400, &e),
            }
        }
        "DELETE" => {
            let query = pedido.caminho.split('?').nth(1).unwrap_or("");
            let mut metodo = "";
            let mut caminho = String::new();
            for par in query.split('&') {
                if let Some((k, v)) = par.split_once('=') {
                    match k {
                        "metodo" => metodo = v,
                        "caminho" => caminho = decodificar(v),
                        _ => {}
                    }
                }
            }
            let mut est = estado.lock().unwrap();
            let antes = est.rotas.len();
            est.rotas.retain(|r| !(r.metodo == metodo && r.caminho == caminho));
            if est.rotas.len() == antes {
                erro_json(fluxo, 404, "nenhum boneco com esse método+caminho");
            } else {
                responder_http(fluxo, 200, &[], "{\"removida\":true}");
            }
        }
        _ => erro_json(fluxo, 405, "/api/rotas aceita GET, POST e DELETE"),
    }
}

fn api_modo(fluxo: &mut TcpStream, estado: &Compartilhado, pedido: &Pedido) {
    if pedido.metodo != "POST" {
        return erro_json(fluxo, 405, "/api/modo só aceita POST");
    }
    let texto = String::from_utf8_lossy(&pedido.corpo);
    let Ok(doc) = analisar(&texto) else {
        return erro_json(fluxo, 400, "JSON inválido");
    };
    let modo = doc.get("modo").and_then(|v| v.como_texto()).unwrap_or("");
    let url = doc.get("url").and_then(|v| v.como_texto()).map(|s| s.to_string());
    let arquivo = doc.get("arquivo").and_then(|v| v.como_texto()).map(|s| s.to_string());
    let mut est = estado.lock().unwrap();
    match modo {
        "mock" => est.modo = Modo::Mock,
        "gravar" => {
            let Some(url) = url.or_else(|| est.url_gravar.clone()) else {
                return erro_json(fluxo, 400, "modo gravar precisa de 'url' (http://…)");
            };
            if !url.starts_with("http://") {
                return erro_json(fluxo, 400, "a URL de gravação precisa começar com http:// (sem TLS na std)");
            }
            est.url_gravar = Some(url);
            if arquivo.is_some() {
                est.arquivo = arquivo;
            }
            est.modo = Modo::Gravar;
        }
        "replay" => {
            if let Some(arq) = arquivo.clone().or_else(|| est.arquivo.clone()) {
                match gravacao::carregar(&arq) {
                    Ok(regs) => {
                        est.gravacoes = regs;
                        est.arquivo = Some(arq);
                    }
                    Err(e) => return erro_json(fluxo, 400, &e),
                }
            }
            est.modo = Modo::Replay;
        }
        _ => return erro_json(fluxo, 400, "modo precisa ser mock, gravar ou replay"),
    }
    let corpo = Valor::obj(vec![
        ("modo", Valor::texto(est.modo.nome())),
        ("gravacoes", Valor::Num(est.gravacoes.len() as f64)),
    ])
    .serializar();
    responder_http(fluxo, 200, &[], &corpo);
}

fn encenar(fluxo: &mut TcpStream, estado: &Compartilhado, pedido: &Pedido) {
    // Decide sem segurar a trava durante rede/atraso.
    enum Acao {
        Mock(Resultado),
        Replay(Option<Registro>),
        Gravar(String),
    }
    let acao = {
        let est = estado.lock().unwrap();
        match est.modo {
            Modo::Mock => Acao::Mock(rotas::responder(&est.rotas, &pedido.metodo, &pedido.caminho)),
            Modo::Replay => Acao::Replay(
                gravacao::replay(&est.gravacoes, &pedido.metodo, &pedido.caminho).cloned(),
            ),
            Modo::Gravar => Acao::Gravar(est.url_gravar.clone().unwrap_or_default()),
        }
    };
    match acao {
        Acao::Mock(Resultado::Ok(resp)) => {
            if resp.atraso_ms > 0 {
                std::thread::sleep(Duration::from_millis(resp.atraso_ms));
            }
            estado.lock().unwrap().registrar_cena(
                &pedido.metodo,
                &pedido.caminho,
                resp.status,
                &format!("mock · {}", resp.rota_nome),
            );
            responder_http(fluxo, resp.status, &resp.cabecalhos, &resp.corpo);
        }
        Acao::Mock(Resultado::NaoEncontrada) => {
            estado.lock().unwrap().registrar_cena(&pedido.metodo, &pedido.caminho, 404, "mock");
            erro_json(
                fluxo,
                404,
                &format!("nenhum boneco encena {} {}", pedido.metodo, pedido.caminho),
            );
        }
        Acao::Mock(Resultado::MetodoErrado(metodos)) => {
            estado.lock().unwrap().registrar_cena(&pedido.metodo, &pedido.caminho, 405, "mock");
            let corpo = Valor::obj(vec![
                ("erro", Valor::texto("caminho existe, método não")),
                (
                    "metodos",
                    Valor::Lista(metodos.iter().map(|m| Valor::texto(m)).collect()),
                ),
            ])
            .serializar();
            responder_http(
                fluxo,
                405,
                &[("Allow".into(), metodos.join(", "))],
                &corpo,
            );
        }
        Acao::Replay(Some(reg)) => {
            estado.lock().unwrap().registrar_cena(&pedido.metodo, &pedido.caminho, reg.status, "replay");
            responder_http(fluxo, reg.status, &reg.cabecalhos, &reg.corpo);
        }
        Acao::Replay(None) => {
            estado.lock().unwrap().registrar_cena(&pedido.metodo, &pedido.caminho, 404, "replay");
            erro_json(
                fluxo,
                404,
                &format!("gravação não tem {} {}", pedido.metodo, pedido.caminho),
            );
        }
        Acao::Gravar(base) => {
            match gravacao::buscar(&base, &pedido.metodo, &pedido.caminho, &pedido.cabecalhos, &pedido.corpo) {
                Ok(reg) => {
                    let (status, cabecalhos, corpo) =
                        (reg.status, reg.cabecalhos.clone(), reg.corpo.clone());
                    {
                        let mut est = estado.lock().unwrap();
                        est.gravacoes
                            .retain(|r| !(r.metodo == reg.metodo && r.caminho == reg.caminho));
                        est.gravacoes.push(reg.mascarado());
                        if let Some(arq) = est.arquivo.clone() {
                            let _ = gravacao::salvar(&arq, &est.gravacoes);
                        }
                        est.registrar_cena(&pedido.metodo, &pedido.caminho, status, "gravar");
                    }
                    responder_http(fluxo, status, &cabecalhos, &corpo);
                }
                Err(e) => {
                    estado.lock().unwrap().registrar_cena(&pedido.metodo, &pedido.caminho, 502, "gravar");
                    erro_json(fluxo, 502, &e);
                }
            }
        }
    }
}

fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut saida = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(n) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                saida.push(n);
                i += 3;
                continue;
            }
        }
        saida.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&saida).to_string()
}
