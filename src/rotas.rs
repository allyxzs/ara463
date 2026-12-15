//! O elenco: rotas mock definidas pelo usuário e o roteador que as encena.
//!
//! Padrão de caminho: segmentos separados por `/`; `:nome` captura um
//! segmento; `*` no fim captura o resto. O corpo pode usar `{{nome}}`
//! para interpolar parâmetros capturados (e `{{metodo}}` / `{{caminho}}`).

use crate::json::Valor;

pub const METODOS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

#[derive(Debug, Clone, PartialEq)]
pub struct Rota {
    pub nome: String,
    pub metodo: String,
    pub caminho: String,
    pub status: u16,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: String,
    pub atraso_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resposta {
    pub status: u16,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: String,
    pub rota_nome: String,
    pub atraso_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resultado {
    Ok(Resposta),
    NaoEncontrada,
    MetodoErrado(Vec<String>),
}

impl Rota {
    pub fn validar(&self) -> Result<(), String> {
        if !METODOS.contains(&self.metodo.as_str()) {
            return Err(format!("método '{}' não é um de {:?}", self.metodo, METODOS));
        }
        if !self.caminho.starts_with('/') {
            return Err("caminho precisa começar com '/'".into());
        }
        if !(100..=599).contains(&self.status) {
            return Err("status precisa estar entre 100 e 599".into());
        }
        if self.atraso_ms > 60_000 {
            return Err("atraso_ms máximo é 60000 (60s)".into());
        }
        Ok(())
    }

    /// Tenta casar o caminho concreto; devolve os parâmetros capturados.
    pub fn casar(&self, caminho: &str) -> Option<Vec<(String, String)>> {
        let padrao: Vec<&str> = self.caminho.split('/').filter(|s| !s.is_empty()).collect();
        let real: Vec<&str> = caminho.split('/').filter(|s| !s.is_empty()).collect();
        let mut params = Vec::new();
        for (i, seg) in padrao.iter().enumerate() {
            if *seg == "*" {
                params.push(("resto".to_string(), real[i.min(real.len())..].join("/")));
                return Some(params);
            }
            let alvo = real.get(i)?;
            if let Some(nome) = seg.strip_prefix(':') {
                params.push((nome.to_string(), alvo.to_string()));
            } else if seg != alvo {
                return None;
            }
        }
        if real.len() == padrao.len() {
            Some(params)
        } else {
            None
        }
    }

    pub fn para_json(&self) -> Valor {
        Valor::obj(vec![
            ("nome", Valor::texto(&self.nome)),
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
            ("atraso_ms", Valor::Num(self.atraso_ms as f64)),
        ])
    }

    pub fn de_json(v: &Valor) -> Result<Rota, String> {
        let metodo = v
            .get("metodo")
            .and_then(|x| x.como_texto())
            .ok_or("falta 'metodo' (texto)")?
            .to_uppercase();
        let caminho = v
            .get("caminho")
            .and_then(|x| x.como_texto())
            .ok_or("falta 'caminho' (texto)")?
            .to_string();
        let nome = v
            .get("nome")
            .and_then(|x| x.como_texto())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{} {}", metodo, caminho));
        let status = v.get("status").and_then(|x| x.como_num()).unwrap_or(200.0) as u16;
        let atraso_ms = v.get("atraso_ms").and_then(|x| x.como_num()).unwrap_or(0.0) as u64;
        let corpo = match v.get("corpo") {
            Some(Valor::Texto(t)) => t.clone(),
            Some(outro) => outro.serializar(),
            None => String::new(),
        };
        let mut cabecalhos = Vec::new();
        if let Some(Valor::Objeto(pares)) = v.get("cabecalhos") {
            for (k, val) in pares {
                if let Some(t) = val.como_texto() {
                    cabecalhos.push((k.clone(), t.to_string()));
                }
            }
        }
        let rota = Rota { nome, metodo, caminho, status, cabecalhos, corpo, atraso_ms };
        rota.validar()?;
        Ok(rota)
    }
}

/// Encena uma requisição contra o elenco. Não dorme o atraso — quem
/// chama (o servidor) aplica `atraso_ms`; a demo só o anuncia.
pub fn responder(rotas: &[Rota], metodo: &str, caminho: &str) -> Resultado {
    let caminho_limpo = caminho.split('?').next().unwrap_or(caminho);
    let mut metodos_do_caminho: Vec<String> = Vec::new();
    for rota in rotas {
        if let Some(params) = rota.casar(caminho_limpo) {
            if rota.metodo == metodo {
                let mut corpo = rota.corpo.clone();
                for (k, v) in &params {
                    corpo = corpo.replace(&format!("{{{{{}}}}}", k), v);
                }
                corpo = corpo
                    .replace("{{metodo}}", metodo)
                    .replace("{{caminho}}", caminho_limpo);
                return Resultado::Ok(Resposta {
                    status: rota.status,
                    cabecalhos: rota.cabecalhos.clone(),
                    corpo,
                    rota_nome: rota.nome.clone(),
                    atraso_ms: rota.atraso_ms,
                });
            }
            if !metodos_do_caminho.contains(&rota.metodo) {
                metodos_do_caminho.push(rota.metodo.clone());
            }
        }
    }
    if metodos_do_caminho.is_empty() {
        Resultado::NaoEncontrada
    } else {
        Resultado::MetodoErrado(metodos_do_caminho)
    }
}

/// Elenco de exemplo da demo e do primeiro `serve` sem arquivo.
pub fn elenco_exemplo() -> Vec<Rota> {
    let r = |nome: &str, metodo: &str, caminho: &str, status: u16, corpo: &str, atraso_ms: u64| Rota {
        nome: nome.to_string(),
        metodo: metodo.to_string(),
        caminho: caminho.to_string(),
        status,
        cabecalhos: vec![("Content-Type".to_string(), "application/json".to_string())],
        corpo: corpo.to_string(),
        atraso_ms,
    };
    vec![
        r(
            "Lista de usuários",
            "GET",
            "/api/usuarios",
            200,
            "{\"usuarios\":[{\"id\":1,\"nome\":\"Ada\"},{\"id\":2,\"nome\":\"Beto\"}],\"total\":2}",
            0,
        ),
        r(
            "Um usuário",
            "GET",
            "/api/usuarios/:id",
            200,
            "{\"id\":\"{{id}}\",\"nome\":\"Usuário {{id}}\",\"duble\":true}",
            0,
        ),
        r(
            "Criar pedido",
            "POST",
            "/api/pedidos",
            201,
            "{\"pedido\":1042,\"situacao\":\"recebido\"}",
            0,
        ),
        r(
            "Relatório lento",
            "GET",
            "/api/relatorio",
            200,
            "{\"relatorio\":\"pronto\",\"linhas\":128}",
            250,
        ),
        r("Apagar usuário", "DELETE", "/api/usuarios/:id", 204, "", 0),
    ]
}
