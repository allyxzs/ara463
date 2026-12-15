//! JSON mínimo (parser + serializador), só com a biblioteca padrão.
//! Suficiente para a API, o arquivo de rotas e o arquivo de gravação.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn obj(pares: Vec<(&str, Valor)>) -> Valor {
        Valor::Objeto(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn texto(s: &str) -> Valor {
        Valor::Texto(s.to_string())
    }
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(p) => p.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn como_num(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn como_lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn serializar(&self) -> String {
        let mut s = String::new();
        self.escrever(&mut s);
        s
    }
    fn escrever(&self, s: &mut String) {
        match self {
            Valor::Nulo => s.push_str("null"),
            Valor::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
            Valor::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    s.push_str(&format!("{}", *n as i64));
                } else {
                    s.push_str(&format!("{}", n));
                }
            }
            Valor::Texto(t) => escrever_texto(t, s),
            Valor::Lista(l) => {
                s.push('[');
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    v.escrever(s);
                }
                s.push(']');
            }
            Valor::Objeto(p) => {
                s.push('{');
                for (i, (k, v)) in p.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    escrever_texto(k, s);
                    s.push(':');
                    v.escrever(s);
                }
                s.push('}');
            }
        }
    }
}

fn escrever_texto(t: &str, s: &mut String) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { b: texto.as_bytes(), i: 0 };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.i != p.b.len() {
        return Err(format!("sobrou conteúdo na posição {}", p.i));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn espiar(&self) -> Result<u8, String> {
        self.b.get(self.i).copied().ok_or_else(|| "fim inesperado".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar()? {
            b'{' => {
                self.i += 1;
                let mut pares = Vec::new();
                self.espacos();
                if self.espiar()? == b'}' {
                    self.i += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    self.espacos();
                    let chave = match self.valor()? {
                        Valor::Texto(t) => t,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.espacos();
                    if self.espiar()? != b':' {
                        return Err("esperava ':' em objeto".into());
                    }
                    self.i += 1;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.espiar()? {
                        b',' => self.i += 1,
                        b'}' => {
                            self.i += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err("esperava ',' ou '}' em objeto".into()),
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.espiar()? == b']' {
                    self.i += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.espiar()? {
                        b',' => self.i += 1,
                        b']' => {
                            self.i += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("esperava ',' ou ']' em lista".into()),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.b[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            Ok(v)
        } else {
            Err(format!("literal inválido, esperava {}", lit))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let ini = self.i;
        while self.i < self.b.len()
            && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.i += 1;
        }
        if ini == self.i {
            return Err(format!("valor inválido na posição {}", ini));
        }
        let t = std::str::from_utf8(&self.b[ini..self.i]).map_err(|_| "número inválido")?;
        t.parse::<f64>().map(Valor::Num).map_err(|_| "número inválido".to_string())
    }
    fn texto(&mut self) -> Result<String, String> {
        // assume aspas de abertura na posição atual
        self.i += 1;
        let mut s = String::new();
        loop {
            let c = self.espiar()?;
            self.i += 1;
            match c {
                b'"' => return Ok(s),
                b'\\' => {
                    let e = self.espiar()?;
                    self.i += 1;
                    match e {
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'/' => s.push('/'),
                        b'n' => s.push('\n'),
                        b'r' => s.push('\r'),
                        b't' => s.push('\t'),
                        b'b' => s.push('\u{0008}'),
                        b'f' => s.push('\u{000c}'),
                        b'u' => {
                            let hex = |p: &mut Parser| -> Result<u32, String> {
                                if p.i + 4 > p.b.len() {
                                    return Err("\\u incompleto".into());
                                }
                                let t = std::str::from_utf8(&p.b[p.i..p.i + 4])
                                    .map_err(|_| "\\u inválido")?;
                                p.i += 4;
                                u32::from_str_radix(t, 16).map_err(|_| "\\u inválido".to_string())
                            };
                            let mut cp = hex(self)?;
                            if (0xD800..0xDC00).contains(&cp)
                                && self.b[self.i..].starts_with(b"\\u")
                            {
                                self.i += 2;
                                let baixo = hex(self)?;
                                cp = 0x10000 + ((cp - 0xD800) << 10) + baixo.saturating_sub(0xDC00);
                            }
                            s.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido".into()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do byte inicial
                    let ini = self.i - 1;
                    let largura = if c < 0x80 {
                        1
                    } else if c >= 0xF0 {
                        4
                    } else if c >= 0xE0 {
                        3
                    } else {
                        2
                    };
                    let fim = (ini + largura).min(self.b.len());
                    match std::str::from_utf8(&self.b[ini..fim]) {
                        Ok(t) => {
                            s.push_str(t);
                            self.i = fim;
                        }
                        Err(_) => return Err("UTF-8 inválido em texto".into()),
                    }
                }
            }
        }
    }
}
