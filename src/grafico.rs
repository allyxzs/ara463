//! Cartaz da temporada: gráfico SVG gerado pelo próprio código a partir
//! do elenco de exemplo — conferido byte a byte nos testes e no CI.

use crate::rotas;
use std::collections::BTreeMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn gerar() -> String {
    let elenco = rotas::elenco_exemplo();
    let mut por_metodo: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &elenco {
        *por_metodo.entry(r.metodo.as_str()).or_insert(0) += 1;
    }
    let cores = |m: &str| match m {
        "GET" => "#2e6b4f",
        "POST" => "#274b73",
        "DELETE" => "#93202f",
        "PUT" => "#7a5c1e",
        "PATCH" => "#5b3a75",
        _ => "#555049",
    };
    let largura = 640;
    let altura = 150 + elenco.len() * 34 + por_metodo.len() * 30;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"Cartaz do ARA 463 Dublê\">\n",
        largura, altura, largura, altura
    ));
    s.push_str(&format!(
        "  <rect width=\"{}\" height=\"{}\" fill=\"#f3e9d2\"/>\n",
        largura, altura
    ));
    // cortinas laterais e sanca
    s.push_str("  <rect width=\"640\" height=\"34\" fill=\"#6d1420\"/>\n");
    for x in (0..640).step_by(32) {
        s.push_str(&format!(
            "  <rect x=\"{}\" width=\"13\" height=\"34\" fill=\"#93202f\"/>\n",
            x + 8
        ));
    }
    s.push_str("  <rect y=\"34\" width=\"640\" height=\"5\" fill=\"#c9a227\"/>\n");
    s.push_str("  <text x=\"320\" y=\"74\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"30\" fill=\"#2b1d12\">ARA 463 · Dublê</text>\n");
    s.push_str("  <text x=\"320\" y=\"98\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-style=\"italic\" font-size=\"14\" fill=\"#6b4a2c\">elenco de exemplo em cena</text>\n");
    let mut y = 132;
    for r in &elenco {
        s.push_str(&format!(
            "  <rect x=\"70\" y=\"{}\" width=\"500\" height=\"26\" rx=\"3\" fill=\"#fffaf0\" stroke=\"#b39b62\"/>\n",
            y - 18
        ));
        s.push_str(&format!(
            "  <rect x=\"70\" y=\"{}\" width=\"86\" height=\"26\" fill=\"{}\"/>\n",
            y - 18,
            cores(&r.metodo)
        ));
        s.push_str(&format!(
            "  <text x=\"113\" y=\"{}\" text-anchor=\"middle\" font-family=\"Courier New,monospace\" font-size=\"13\" fill=\"#ffeec2\">{}</text>\n",
            y, r.metodo
        ));
        s.push_str(&format!(
            "  <text x=\"168\" y=\"{}\" font-family=\"Courier New,monospace\" font-size=\"13\" fill=\"#2b1d12\">{} → {}</text>\n",
            y,
            esc(&r.caminho),
            r.status
        ));
        s.push_str(&format!(
            "  <text x=\"560\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#6b4a2c\">{}</text>\n",
            y,
            esc(&r.nome)
        ));
        y += 34;
    }
    y += 8;
    s.push_str(&format!(
        "  <text x=\"70\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#2b1d12\">Bonecos por figurino (método)</text>\n",
        y
    ));
    y += 12;
    for (metodo, n) in &por_metodo {
        y += 30;
        let barra = n * 90;
        s.push_str(&format!(
            "  <text x=\"70\" y=\"{}\" font-family=\"Courier New,monospace\" font-size=\"13\" fill=\"#2b1d12\">{}</text>\n",
            y, metodo
        ));
        s.push_str(&format!(
            "  <rect x=\"150\" y=\"{}\" width=\"{}\" height=\"16\" fill=\"{}\"/>\n",
            y - 13,
            barra,
            cores(metodo)
        ));
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#2b1d12\">{}</text>\n",
            158 + barra,
            y,
            n
        ));
    }
    s.push_str("</svg>\n");
    s
}
