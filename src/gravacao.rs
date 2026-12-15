//! Gravação e replay: o ensaio gravado em arquivo local.
//!
//! No modo gravar, o Dublê faz proxy para a URL que o usuário indicar
//! (só `http://` — a biblioteca padrão do Rust não tem TLS) e salva cada
//! resposta num arquivo JSON local. Antes de salvar, os cabeçalhos
//! sensíveis (`Authorization`, `Cookie`, `Set-Cookie`, `X-Api-Key`) são
//! mascarados — o segredo nunca vai para o disco. No modo replay, as
//! respostas vêm do arquivo, sem rede nenhuma.

use crate::json::{analisar, Valor};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub const MASCARA: &str = "***mascarado***";
const SENSIVEIS: [&str; 4] = ["authorization", "cookie", "set-cookie", "x-api-key"];

#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    pub metodo: String,
    pub caminho: String,
    pub status: u16,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: String,
}

pub fn mascarar(cabecalhos: &[(String, String)]) -> Vec<(String, String)> {
    cabecalhos
        .iter()
        .map(|(k, v)| {
            if SENSIVEIS.contains(&k.to_lowercase().as_str()) {
                (k.clone(), MASCARA.to_string())
            } else {
                (k.clone(), v.clone())
            }
        })
        .collect()
}

impl Registro {
    pub fn mascarado(&self) -> Registro {
        Registro { cabecalhos: mascarar(&self.cabecalhos), ..self.clone() }
    }
    pub fn para_json(&self) -> Valor {
        Valor::obj(vec![
            ("metodo", Valor::texto(&self.metodo)),
            ("caminho", Valor::texto(&self.caminho)),
            ("status", Valor::Num(self.status as f64)),
            (
                "cabecalhos",
                Valor::Objeto(
                    self.cabecalhos
                        .iter()
                        .map(|(k, v)| (k.clone(), Valor::texto(v)))
                        .collect(),
                ),
            ),
            ("corpo", Valor::texto(&self.corpo)),
        ])
    }
    pub fn de_json(v: &Valor) -> Result<Registro, String> {
        let mut cabecalhos = Vec::new();
        if let Some(Valor::Objeto(pares)) = v.get("cabecalhos") {
            for (k, val) in pares {
                if let Some(t) = val.como_texto() {
                    cabecalhos.push((k.clone(), t.to_string()));
                }
            }
        }
        Ok(Registro {
            metodo: v.get("metodo").and_then(|x| x.como_texto()).ok_or("registro sem 'metodo'")?.to_string(),
            caminho: v.get("caminho").and_then(|x| x.como_texto()).ok_or("registro sem 'caminho'")?.to_string(),
            status: v.get("status").and_then(|x| x.como_num()).unwrap_or(200.0) as u16,
            cabecalhos,
            corpo: v.get("corpo").and_then(|x| x.como_texto()).unwrap_or("").to_string(),
        })
    }
}

pub fn salvar(caminho_arquivo: &str, registros: &[Registro]) -> Result<(), String> {
    let doc = Valor::obj(vec![
        ("duble", Valor::texto("gravacao")),
        ("versao", Valor::Num(1.0)),
        (
            "registros",
            Valor::Lista(registros.iter().map(|r| r.mascarado().para_json()).collect()),
        ),
    ]);
    std::fs::write(caminho_arquivo, format!("{}\n", doc.serializar()))
        .map_err(|e| format!("não consegui gravar {}: {}", caminho_arquivo, e))
}

pub fn carregar(caminho_arquivo: &str) -> Result<Vec<Registro>, String> {
    let texto = std::fs::read_to_string(caminho_arquivo)
        .map_err(|e| format!("não consegui ler {}: {}", caminho_arquivo, e))?;
    let doc = analisar(&texto)?;
    let lista = doc
        .get("registros")
        .and_then(|v| v.como_lista())
        .ok_or("arquivo de gravação sem lista 'registros'")?;
    lista.iter().map(Registro::de_json).collect()
}

/// Replay: procura método+caminho exatos (a query faz parte da chave).
pub fn replay<'a>(registros: &'a [Registro], metodo: &str, caminho: &str) -> Option<&'a Registro> {
    registros.iter().find(|r| r.metodo == metodo && r.caminho == caminho)
}

/// Proxy de gravação: busca `caminho` na base indicada pelo usuário.
/// Só `http://` (sem TLS na std). Devolve o registro como veio; quem
/// salva mascara antes (ver `salvar`).
pub fn buscar(
    base: &str,
    metodo: &str,
    caminho: &str,
    cabecalhos_req: &[(String, String)],
    corpo_req: &[u8],
) -> Result<Registro, String> {
    let resto = base
        .strip_prefix("http://")
        .ok_or("a URL de gravação precisa começar com http:// (a std do Rust não tem TLS; https não é suportado)")?;
    let (autoridade, prefixo) = match resto.find('/') {
        Some(i) => (&resto[..i], &resto[i..]),
        None => (resto, ""),
    };
    if autoridade.is_empty() {
        return Err("URL de gravação sem host".into());
    }
    let destino = format!("{}{}", prefixo.trim_end_matches('/'), caminho);
    let mut fluxo = TcpStream::connect(autoridade)
        .map_err(|e| format!("não conectei em {}: {}", autoridade, e))?;
    fluxo.set_read_timeout(Some(Duration::from_secs(15))).ok();
    let mut pedido = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        metodo, destino, autoridade
    );
    for (k, v) in cabecalhos_req {
        let kl = k.to_lowercase();
        if kl == "host" || kl == "connection" || kl == "content-length" {
            continue;
        }
        pedido.push_str(&format!("{}: {}\r\n", k, v));
    }
    pedido.push_str(&format!("Content-Length: {}\r\n\r\n", corpo_req.len()));
    fluxo.write_all(pedido.as_bytes()).map_err(|e| e.to_string())?;
    fluxo.write_all(corpo_req).map_err(|e| e.to_string())?;
    let mut bruto = Vec::new();
    fluxo.read_to_end(&mut bruto).map_err(|e| e.to_string())?;
    interpretar_resposta(&bruto, metodo, caminho)
}

pub fn interpretar_resposta(bruto: &[u8], metodo: &str, caminho: &str) -> Result<Registro, String> {
    let texto = String::from_utf8_lossy(bruto);
    let (cabeca, corpo_bruto) = texto
        .split_once("\r\n\r\n")
        .ok_or("resposta do servidor de origem sem cabeçalhos")?;
    let mut linhas = cabeca.lines();
    let status: u16 = linhas
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or("linha de status inválida na origem")?;
    let mut cabecalhos = Vec::new();
    let mut chunked = false;
    for linha in linhas {
        if let Some((k, v)) = linha.split_once(':') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if k.eq_ignore_ascii_case("transfer-encoding") && v.to_lowercase().contains("chunked") {
                chunked = true;
            }
            if !k.eq_ignore_ascii_case("transfer-encoding")
                && !k.eq_ignore_ascii_case("content-length")
                && !k.eq_ignore_ascii_case("connection")
            {
                cabecalhos.push((k, v));
            }
        }
    }
    let corpo = if chunked {
        deschunk(corpo_bruto)
    } else {
        corpo_bruto.to_string()
    };
    Ok(Registro {
        metodo: metodo.to_string(),
        caminho: caminho.to_string(),
        status,
        cabecalhos,
        corpo,
    })
}

fn deschunk(s: &str) -> String {
    let mut resto = s;
    let mut saida = String::new();
    loop {
        let Some((linha, depois)) = resto.split_once("\r\n") else { break };
        let Ok(n) = usize::from_str_radix(linha.trim(), 16) else { break };
        if n == 0 {
            break;
        }
        let fim = n.min(depois.len());
        saida.push_str(&depois[..fim]);
        resto = depois[fim..].strip_prefix("\r\n").unwrap_or(&depois[fim..]);
    }
    saida
}
